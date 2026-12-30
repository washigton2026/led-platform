//! Servidor de controlo sobre **Unix Domain Socket**, owner-only (ADR-0014).
//!
//! ## O desenho que importa: **um só aplicador**
//!
//! As threads de ligação **nunca tocam** o `ShowRuntime`. Elas analisam, validam e
//! **enfileiram**; o laço principal aplica no **limite do tick** e responde. É o que o
//! `control-protocol.md` §"Isolamento do hot-path" exige, e tem duas consequências que valem
//! mais que a conformidade:
//!
//! - o runtime continua com **um único dono**, então o determinismo do ADR-0023 sobrevive à
//!   chegada da concorrência;
//! - `status` não passa pela fila — lê um **snapshot** publicado pelo laço. Consultar nunca
//!   compete com comandar.
//!
//! ## Segurança
//!
//! Socket em `0o600` (só o dono lê/escreve), aplicado **depois** do bind e verificado por
//! teste. Não há TCP: `0.0.0.0` não é sequer representável aqui, que é a forma mais forte de
//! cumprir a regra do ADR-0014.

#![cfg(unix)]

use crate::proto::{
    code, err_line, event_line, jstr, lista_json, negociar, ok_line, Cmd, EstadoDaLigacao, ProtoError,
    Request, Versao,
};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};

/// Definidos em [`crate::limits`] (sem `cfg`, TD-021); reexportados para que os caminhos
/// `server::MAX_LINE` e `server::REPLY_TIMEOUT` continuem válidos.
pub use crate::limits::{MAX_LINE, REPLY_TIMEOUT};

/// Snapshot que o laço publica e o `status` lê. Consultar não compete com comandar.
///
/// ## Porque `state` é `State` e não `String`
///
/// Era `String`, e `Default` dava-lhe a **string vazia**. Como o laço só publica o primeiro
/// instantâneo no fim do primeiro tick, havia uma janela em que o `status` respondia
/// `"state":""` — que **não é** nenhum dos oito estados do ADR-0023, e cai fora da união
/// fechada que o contrato gerado (ADR-0027) declara ao browser como `DaemonState`.
///
/// Com o tipo, esse valor **não é sequer representável**. É a mesma escolha que o GS3 fez ao
/// não ter TCP (`0.0.0.0` não é representável) e que o ADR-0026 fez ao escolher SSE em vez de
/// WebSocket: uma garantia por construção vale mais que uma verificação em runtime.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub state: led_daemon::State,
    pub position_ms: u64,
    pub show_id: Option<u64>,
    pub duration_ms: u64,
    pub ticks: u64,
    /// **A contabilidade de cada nó, com o endereço** (ADR-0029 §8).
    ///
    /// É a forma exacta que o [`crate::output::OutputManager::por_alvo`] devolve — tuplo e não
    /// struct **de propósito**: uma struct aqui seria uma segunda representação do mesmo facto,
    /// e o dia em que divergisse da do produtor seria invisível. Os nomes dos campos nascem
    /// uma só vez, na fronteira do fio ([`outputs_json`]).
    ///
    /// Lista **vazia** significa ausência de saída — nunca zeros fabricados para nós que não
    /// existem, e nunca um total somado (a alternativa D que o ADR-0029 §8 rejeita).
    pub outputs: Vec<(SocketAddr, u64, u64)>,
}

/// O instantâneo inicial é **`Idle`** — o estado com que `ShowRuntime::new()` realmente
/// começa (ADR-0023).
///
/// Não é fabricar uma medição: é o estado inicial **contratual** da máquina. O que a
/// correção removeu foi a capacidade de o tipo representar um valor que o runtime nunca tem.
impl Default for Snapshot {
    fn default() -> Self {
        Self {
            state: led_daemon::State::Idle,
            position_ms: 0,
            show_id: None,
            duration_ms: 0,
            ticks: 0,
            outputs: Vec::new(),
        }
    }
}

/// Serializa a contabilidade por alvo para o corpo do `status` (ADR-0029 §8).
///
/// **Este é o único sítio onde os nomes `addr`/`frames`/`errors` são escritos.** O `Snapshot`
/// guarda tuplos precisamente para que a nomeação aconteça uma vez só, aqui, na fronteira do
/// fio — e é daqui que o caminho B do gate de contrato os extrai.
///
/// `snake_case` porque é o que o fio leva: o console traduz transporte, não vocabulário
/// (ADR-0026 §15).
pub fn outputs_json(outputs: &[(SocketAddr, u64, u64)]) -> String {
    let mut s = String::from("[");
    for (i, (addr, frames, errors)) in outputs.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        // O `addr` vai por `escape` como qualquer string: um `SocketAddr` só produz dígitos,
        // pontos, dois-pontos e parênteses rectos, mas escrever a excepção seria assumir que
        // a origem deste valor nunca muda.
        s.push_str(&format!(
            r#"{{"addr":"{}","frames":{frames},"errors":{errors}}}"#,
            crate::json::escape(&addr.to_string())
        ));
    }
    s.push(']');
    s
}

/// Um comando à espera de ser aplicado pelo laço principal.
pub struct Job {
    pub cmd: Cmd,
    pub reply: mpsc::Sender<Result<Vec<(&'static str, String)>, ProtoError>>,
}

/// O que o servidor e o laço partilham.
pub struct ControlPlane {
    jobs_tx: mpsc::Sender<Job>,
    jobs_rx: Mutex<mpsc::Receiver<Job>>,
    pub snapshot: Mutex<Snapshot>,
    /// Cada subscritor com **o dialecto da sua ligação** (ADR-0031, decisão 3): o mesmo evento
    /// sai em `v:1` para uma e em `v:2` para outra.
    subs: Mutex<Vec<(Versao, mpsc::Sender<String>)>>,
    pub shutdown: Arc<AtomicBool>,
    pending_token: Mutex<Option<String>>,
    token_seq: AtomicU64,
}

impl ControlPlane {
    pub fn new(shutdown: Arc<AtomicBool>) -> Arc<Self> {
        let (tx, rx) = mpsc::channel();
        Arc::new(Self {
            jobs_tx: tx,
            jobs_rx: Mutex::new(rx),
            snapshot: Mutex::new(Snapshot::default()),
            subs: Mutex::new(Vec::new()),
            shutdown,
            pending_token: Mutex::new(None),
            token_seq: AtomicU64::new(0),
        })
    }

    /// Tira os trabalhos pendentes. Chamado pelo laço, **entre** ticks.
    pub fn drain_jobs(&self) -> Vec<Job> {
        let rx = self.jobs_rx.lock().expect("jobs_rx");
        rx.try_iter().collect()
    }

    /// Publica um evento para quem fez `subscribe`. Ligações mortas são **podadas** — sem
    /// isto, um cliente que morre deixa um `Sender` a acumular para sempre.
    ///
    /// Serializa **uma vez por versão presente**, não uma vez por subscritor nem uma vez para
    /// todos: o payload é o mesmo em todas as versões (um evento novo é aditivo, ADR-0027
    /// Emenda 4), o envelope não.
    pub fn broadcast(&self, payload: &str) {
        let mut linhas: Vec<(Versao, String)> = Vec::new();
        let mut subs = self.subs.lock().expect("subs");
        subs.retain(|(v, s)| {
            let linha = match linhas.iter().find(|(lv, _)| lv == v) {
                Some((_, l)) => l.clone(),
                None => {
                    let l = event_line(*v, payload);
                    linhas.push((*v, l.clone()));
                    l
                }
            };
            s.send(linha).is_ok()
        });
    }

    pub fn subscribers(&self) -> usize {
        self.subs.lock().expect("subs").len()
    }

    fn new_token(&self) -> String {
        let n = self.token_seq.fetch_add(1, Ordering::Relaxed);
        // Token de uso único e curta validade. Não é segredo criptográfico: o socket já é
        // owner-only, e a confirmação existe contra o ENGANO, não contra um atacante que já
        // tem a credencial do dono.
        let t = format!("cfm-{n}-{:x}", std::process::id());
        *self.pending_token.lock().expect("token") = Some(t.clone());
        t
    }

    fn take_token(&self, given: &str) -> bool {
        let mut g = self.pending_token.lock().expect("token");
        match g.as_deref() {
            Some(t) if t == given => {
                *g = None; // uso único
                true
            }
            _ => false,
        }
    }
}

/// O servidor. `Drop` remove o ficheiro do socket.
pub struct Server {
    listener: UnixListener,
    path: std::path::PathBuf,
    /// As versões que este servidor negoceia. Em produção é **sempre** [`crate::proto::SUPORTADAS`]
    /// — `bind` não aceita outra coisa, e o gate `tests/versoes_gate.rs` reprova qualquer uso de
    /// [`Server::com_versoes`] em `src/`.
    versoes: &'static [u64],
}

impl Server {
    /// Cria o socket em `path` com permissões **owner-only**.
    ///
    /// Um socket órfão de uma execução anterior é removido — sem isso, o daemon recusaria
    /// arrancar depois de qualquer paragem abrupta (e, sem tratamento de sinais, paragem
    /// abrupta é o caso comum).
    pub fn bind(path: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        if path.exists() {
            let _ = std::fs::remove_file(&path);
        }
        let listener = UnixListener::bind(&path)?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        Ok(Self { listener, path, versoes: crate::proto::SUPORTADAS })
    }

    /// Substitui o conjunto de versões negociadas. **Só para testes** (D-M1-1): é o que deixa
    /// provar o invariante 4 do ADR-0031 — duas ligações em dialectos diferentes — sem pôr
    /// uma v2 vazia em produção. Com uma só versão, «versão da ligação» e «versão do daemon»
    /// são indistinguíveis (ADR-0029 §8) e o teste não provaria nada.
    ///
    /// # Panics
    /// Se o conjunto for vazio, tiver um `0`, exceder [`crate::proto::MAX_ACCEPTS`] ou não for
    /// estritamente crescente — erro de quem escreve o teste, não entrada do fio.
    pub fn com_versoes(mut self, versoes: &'static [u64]) -> Self {
        assert!(!versoes.is_empty(), "conjunto de versões vazio");
        assert!(versoes.len() <= crate::proto::MAX_ACCEPTS, "conjunto de versões grande demais");
        assert!(versoes.iter().all(|&v| v >= 1), "versão 0 não existe");
        assert!(versoes.windows(2).all(|w| w[0] < w[1]), "versões têm de ser estritamente crescentes");
        self.versoes = versoes;
        self
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    /// Aceita ligações numa thread própria. Cada ligação ganha a sua.
    pub fn spawn(self, cp: Arc<ControlPlane>) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            for stream in self.listener.incoming() {
                match stream {
                    Ok(s) => {
                        let cp = Arc::clone(&cp);
                        let versoes = self.versoes;
                        std::thread::spawn(move || {
                            // Uma ligação problemática não pode derrubar o daemon.
                            let _ = handle_connection(s, cp, versoes);
                        });
                    }
                    Err(_) => break, // listener fechado
                }
            }
            let _ = std::fs::remove_file(&self.path);
        })
    }
}

/// Trata uma ligação até ao EOF.
///
/// ## Porque não `lines()`
///
/// `BufReader::lines()` só devolve a linha quando encontra `\n`, e faz crescer a `String` sem
/// teto até lá. Verificar `MAX_LINE` **na linha devolvida** chega tarde: para a verificação
/// correr, o daemon já alojou tudo o que o atacante escreveu. O limite de 64 KiB existe
/// precisamente contra o cliente que nunca envia `\n`, e era exatamente esse o caso contra o
/// qual não protegia. Aqui o teto é imposto **durante** a leitura, por `take(MAX_LINE + 1)`:
/// o `+1` é o que permite distinguir uma linha de exatamente 64 KiB (legítima) de uma que
/// passou do limite.
///
/// ## O estado da ligação
///
/// Vive **na pilha desta thread** e em mais lado nenhum: nenhuma outra ligação o lê nem o
/// escreve, portanto a negociação por ligação não acrescenta estado partilhado nem locks. O
/// único caminho que cruza ligações continua a ser o `broadcast`, que recebe a versão no
/// momento do `subscribe`.
fn handle_connection(
    stream: UnixStream,
    cp: Arc<ControlPlane>,
    versoes: &'static [u64],
) -> std::io::Result<()> {
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let mut estado = EstadoDaLigacao::PorNegociar;
    let mut buf: Vec<u8> = Vec::new();

    loop {
        buf.clear();
        // O `take` é recriado a cada volta: o teto é por linha, não por ligação.
        let n = match reader.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf) {
            Ok(0) => break, // EOF
            Ok(n) => n,
            Err(_) => break,
        };

        // Sem `\n` e com o teto esgotado: a linha excede o limite e o resto **continua por
        // ler** no socket.
        if n > MAX_LINE && !buf.ends_with(b"\n") {
            let e = ProtoError::new(code::BAD_REQUEST, "linha demasiado longa");
            let _ = writeln!(writer, "{}", err_line(estado.versao_de_resposta(), None, &e));
            let _ = writer.flush();
            // Fechamos, não drenamos. Drenar até ao próximo `\n` é ler uma quantidade que o
            // atacante escolhe — a mesma negação de serviço, só que num sítio diferente. E
            // continuar sem drenar era pior ainda: a leitura seguinte retomaria a meio da
            // linha gigante e o resto seria analisado como um pedido novo, dando ao atacante
            // um modo de injetar pedidos que o cliente nunca escreveu. Fechar é a única saída
            // limitada, e o enquadramento por linha já não é recuperável nesta ligação.
            break;
        }

        let linha = match std::str::from_utf8(&buf) {
            Ok(s) => s.trim_end_matches('\n').trim_end_matches('\r'),
            Err(_) => break, // o mesmo desfecho que `lines()` dava a bytes inválidos
        };
        if linha.trim().is_empty() {
            continue;
        }

        let req = match Request::analisar(linha, estado, versoes) {
            Ok(r) => r,
            Err(e) => {
                writeln!(writer, "{}", err_line(estado.versao_de_resposta(), e.id, &e.err))?;
                continue;
            }
        };

        // Handshake obrigatório: nada é aceite antes dele (control-protocol.md).
        if estado == EstadoDaLigacao::PorNegociar && !matches!(req.cmd, Cmd::Hello { .. }) {
            let e = ProtoError::new(code::UNAUTHENTICATED, "envie `hello` primeiro");
            writeln!(writer, "{}", err_line(Versao::CHAO, Some(req.id), &e))?;
            continue;
        }

        // A versão em que **este pedido** é respondido. O `hello` responde-se no chão
        // (ADR-0031, decisão 1 — o exemplo do ADR é `← {"v":1,…,"accepts":[1,2]}`), mesmo
        // quando vincula a ligação a outra versão: lê-se **antes** do match, por isso a
        // resposta ao `hello` ainda sai em `v:1` e só a linha seguinte passa a N.
        let versao_da_resposta = estado.versao_de_resposta();

        let resposta = match &req.cmd {
            Cmd::Hello { client, accepts } => match estado {
                // D-M1-3: um segundo `hello` não renegoceia. Mudar o dialecto a meio da ligação
                // deixaria um subscritor já registado a receber eventos na versão antiga.
                EstadoDaLigacao::Vinculada(v) => Err(ProtoError::new(
                    code::BAD_REQUEST,
                    format!("ligação já vinculada a v={}; um segundo hello não renegoceia", v.numero()),
                )),
                EstadoDaLigacao::PorNegociar => match negociar(accepts, versoes) {
                    Ok(v) => {
                        estado = EstadoDaLigacao::Vinculada(v);
                        Ok(vec![
                            ("engine", jstr(concat!("lumyx-daemon/", env!("CARGO_PKG_VERSION")))),
                            // ADR-0031 decisão 2: derivado do conjunto suportado, nunca literal.
                            ("accepts", lista_json(versoes)),
                            // D-M1-4: a versão escolhida é **dita**, não recalculada pelo cliente.
                            ("protocol", v.numero().to_string()),
                            ("client", jstr(client)),
                        ])
                    }
                    // Decisão 4: sem intersecção, recusa explícita — e a ligação continua viva.
                    Err(e) => Err(e),
                },
            },
            Cmd::Ping => Ok(vec![("pong", "true".into())]),
            // Decisão 7: a versão **da ligação**, não o tecto do daemon — esse já viajou no
            // `accepts` do `hello`, e devolvê-lo aqui seria uma segunda fonte do mesmo facto.
            Cmd::Version => Ok(vec![
                ("protocol", estado.versao_de_resposta().numero().to_string()),
                ("engine", jstr(env!("CARGO_PKG_VERSION"))),
            ]),
            Cmd::Status => {
                let s = cp.snapshot.lock().expect("snapshot").clone();
                Ok(vec![
                    ("state", jstr(s.state.as_str())),
                    ("position_ms", s.position_ms.to_string()),
                    ("duration_ms", s.duration_ms.to_string()),
                    ("ticks", s.ticks.to_string()),
                    (
                        "show_id",
                        s.show_id.map(|i| i.to_string()).unwrap_or_else(|| "null".into()),
                    ),
                    // ADR-0029 §8: a contabilidade por nó. Aditivo — o IPC v1 não ganha
                    // comando nenhum, é um campo numa resposta que já existia.
                    ("outputs", outputs_json(&s.outputs)),
                ])
            }
            Cmd::Subscribe => {
                let (tx, rx) = mpsc::channel::<String>();
                cp.subs.lock().expect("subs").push((estado.versao_de_resposta(), tx));
                // Escritor próprio: esta ligação passa a ter dois sentidos, e o leitor não
                // pode ficar bloqueado à espera de eventos para continuar a aceitar comandos.
                let mut w = writer.try_clone()?;
                std::thread::spawn(move || {
                    for ev in rx {
                        if writeln!(w, "{ev}").is_err() {
                            break;
                        }
                    }
                });
                Ok(vec![("subscribed", "true".into())])
            }
            Cmd::Shutdown { confirm } => match confirm {
                Some(t) if cp.take_token(t) => {
                    cp.shutdown.store(true, Ordering::Relaxed);
                    Ok(vec![("shutting_down", "true".into())])
                }
                Some(_) => Err(ProtoError::new(
                    code::CONFIRMATION_REQUIRED,
                    "token inválido ou já usado; peça outro",
                )),
                None => {
                    let t = cp.new_token();
                    Err(ProtoError::new(
                        code::CONFIRMATION_REQUIRED,
                        format!("repita com \"confirm\":\"{t}\""),
                    ))
                }
            },
            outro if outro.touches_runtime() => {
                // **Enfileira** — não aplica. O laço é o único aplicador.
                let (tx, rx) = mpsc::channel();
                match cp.jobs_tx.send(Job { cmd: outro.clone(), reply: tx }) {
                    Ok(()) => rx.recv_timeout(REPLY_TIMEOUT).unwrap_or_else(|_| {
                        Err(ProtoError::new(code::ENGINE_BUSY, "o laço não respondeu a tempo"))
                    }),
                    Err(_) => Err(ProtoError::new(code::ENGINE_BUSY, "o daemon está a encerrar")),
                }
            }
            outro => Err(ProtoError::new(code::UNKNOWN_COMMAND, outro.name())),
        };

        match resposta {
            Ok(extra) => writeln!(writer, "{}", ok_line(versao_da_resposta, req.id, &extra))?,
            Err(e) => writeln!(writer, "{}", err_line(versao_da_resposta, Some(req.id), &e))?,
        }
        writer.flush()?;
    }
    Ok(())
}

/// Mapeia o resultado do runtime para a resposta do protocolo. Vive aqui para que `run.rs`
/// não precise de conhecer códigos de protocolo.
pub fn runtime_result_to_reply(
    r: Result<Vec<led_daemon::Event>, led_daemon::Rejected>,
    state: led_daemon::State,
    position_ms: u64,
) -> Result<Vec<(&'static str, String)>, ProtoError> {
    match r {
        Ok(evs) => Ok(vec![
            ("state", jstr(state.as_str())),
            ("position_ms", position_ms.to_string()),
            ("events", evs.len().to_string()),
        ]),
        // O código de recusa do ADR-0023 vai **inalterado** para o fio. Foi para isto que o
        // contrato foi congelado na GS1.6: `no_show_loaded` significa o mesmo dos dois lados.
        Err(rej) => Err(ProtoError::new(
            leak(rej.code()),
            format!("{rej:?}"),
        )),
    }
}

/// `Rejected::code()` já devolve `&'static str`; este passo existe só para o tornar explícito.
fn leak(s: &'static str) -> &'static str {
    s
}

/// Erros de política do daemon (pré-voo, carregamento) → códigos do protocolo.
pub fn policy_error(detail: impl Into<String>) -> ProtoError {
    ProtoError::new(code::REFUSED_BY_POLICY, detail)
}

pub fn load_error(detail: impl Into<String>) -> ProtoError {
    ProtoError::new(code::LOAD_FAILED, detail)
}

/// Clientes: HashMap reservado para GS4 (identidade por ligação). Declarado para que o tipo
/// exista quando for preciso, sem lógica a sustentar hoje.
pub type ClientRegistry = HashMap<u64, String>;
