//! Protocolo de controlo **v1** — tipos e (des)serialização.
//!
//! Concretiza o `docs/architecture/control-protocol.md`: uma mensagem por linha, `id` a
//! correlacionar pedido e resposta, `v` negociado no `hello`, e **códigos de erro
//! enumerados** — nunca string livre.
//!
//! ## O que este módulo NÃO faz
//!
//! Não abre sockets e não toca no `ShowRuntime`. É só o formato. Isso torna todo o protocolo
//! testável sem rede — e é o que permite que os testes adversariais do parser corram em
//! microssegundos em vez de dependerem de um servidor.

use crate::json::{escape, parse, Json};

/// **Fonte única** das versões que este daemon fala (ADR-0031, decisão 2).
///
/// O `accepts` do `hello` — nos **dois** sentidos — e a lista nomeada nas recusas **derivam
/// daqui**; nenhum volta a ser um literal independente. É o precedente do `OutputProtocol::ALL`
/// (ADR-0024): a lista deriva do sítio que já define o comportamento, e por isso **não pode
/// divergir dele**.
///
/// **Continua com um só elemento** (decisão D-M1-1 do proprietário, 2026-12-28): o mecanismo da
/// negociação está implementado, mas a v2 só entra **aqui** com o primeiro comando que a exija
/// (o blackout do D6, M2 2.1). Uma v2 vazia seria um número novo, não capacidade nova (ADR-0031,
/// «o que este ADR não faz»). Os testes provam a negociação com um conjunto **injectado**
/// (`Server::com_versoes`), e um gate estrutural impede a produção de o usar.
pub const SUPORTADAS: &[u64] = &[1];

/// Máximo de entradas num `accepts` (D-M1-5). Uma lista maior não é um cliente real deste
/// projecto — é lixo ou ataque, e é recusada pela **forma**, antes de qualquer intersecção.
pub const MAX_ACCEPTS: usize = 16;

/// Uma versão do protocolo **que um dos lados declarou falar**.
///
/// O campo é privado: só se constrói por [`Versao::de`] (a partir de um conjunto suportado) ou
/// pela constante [`Versao::CHAO`]. É o que torna irrepresentável o emissor que «não sabe em que
/// versão está» (ADR-0031, decisão 3): `ok_line`, `err_line` e `event_line` **exigem** uma.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Versao(u64);

impl Versao {
    /// A v1 é o **chão** (ADR-0031, decisão 1): o `hello` viaja sempre nela, e tudo o que se
    /// emite antes do vínculo sai nela (decisão 6). Permanente — um chão que muda não é chão.
    pub const CHAO: Versao = Versao(1);

    /// `Some` só se `n` pertence a `suportadas`.
    pub fn de(n: u64, suportadas: &[u64]) -> Option<Versao> {
        suportadas.contains(&n).then_some(Versao(n))
    }

    pub fn numero(self) -> u64 {
        self.0
    }
}

/// O estado de versão **de uma ligação** (ADR-0031, decisão 3).
///
/// Um `enum` e não um `Option<u64>` nem um `u64` com 1 por omissão: «ainda não negociado» e
/// «versão 1» **não podem colapsar** num só valor — é a regra do `Integrity` do GS2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstadoDaLigacao {
    PorNegociar,
    Vinculada(Versao),
}

impl EstadoDaLigacao {
    /// A versão em que se **responde** nesta ligação: o chão antes do vínculo (decisão 6), a
    /// versão negociada depois.
    pub fn versao_de_resposta(self) -> Versao {
        match self {
            EstadoDaLigacao::PorNegociar => Versao::CHAO,
            EstadoDaLigacao::Vinculada(v) => v,
        }
    }
}

/// Uma lista de versões em JSON (`[1,2]`). **O único formatador de listas de versões** — o
/// `accepts` do `hello` e o detalhe das recusas passam todos por aqui.
pub fn lista_json(versoes: &[u64]) -> String {
    let mut s = String::from("[");
    for (i, v) in versoes.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&v.to_string());
    }
    s.push(']');
    s
}

/// As versões que **este binário** fala, em JSON, derivadas **exclusivamente** de
/// [`SUPORTADAS`]. É o que os clientes (`ledctl`, console) põem no `accepts` do pedido.
pub fn accepts_json() -> String {
    lista_json(SUPORTADAS)
}

/// A versão da ligação: **a maior da intersecção** (ADR-0031, decisão 3).
///
/// Sem intersecção — incluindo `cliente == []` — é `unsupported_version`, e o detalhe nomeia
/// **os dois conjuntos** (decisão 4): uma recusa que não diz o que o outro lado fala obriga a
/// adivinhar. Nunca se degrada em silêncio.
pub fn negociar(cliente: &[u64], daemon: &[u64]) -> Result<Versao, ProtoError> {
    cliente
        .iter()
        .filter(|v| daemon.contains(v))
        .max()
        .map(|&v| Versao(v))
        .ok_or_else(|| {
            ProtoError::new(
                code::UNSUPPORTED_VERSION,
                format!(
                    "cliente aceita {}; este daemon aceita {}",
                    lista_json(cliente),
                    lista_json(daemon)
                ),
            )
        })
}

// ── Códigos de erro (enumerados, do control-protocol.md) ─────────────────────

pub mod code {
    /// Comando antes do `hello`.
    pub const UNAUTHENTICATED: &str = "unauthenticated";
    /// `v` desconhecida.
    pub const UNSUPPORTED_VERSION: &str = "unsupported_version";
    pub const UNKNOWN_COMMAND: &str = "unknown_command";
    pub const INVALID_ARGS: &str = "invalid_args";
    /// Ação irreversível sem `confirm`.
    pub const CONFIRMATION_REQUIRED: &str = "confirmation_required";
    /// Recusado por política (ex.: pré-voo, WiFi — ADR-0005).
    pub const REFUSED_BY_POLICY: &str = "refused_by_policy";
    /// O daemon não conseguiu processar (fila cheia, a encerrar).
    pub const ENGINE_BUSY: &str = "engine_busy";
    /// Erro ao ler o `.lumyx`.
    pub const LOAD_FAILED: &str = "load_failed";
    pub const BAD_REQUEST: &str = "bad_request";
}

/// Erro de protocolo: código **enumerado** + detalhe humano.
#[derive(Clone, Debug, PartialEq)]
pub struct ProtoError {
    pub code: &'static str,
    pub detail: String,
}

impl ProtoError {
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self { code, detail: detail.into() }
    }
}

// ── Pedido ───────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    /// Handshake **obrigatório**. Nada mais é aceite antes dele.
    ///
    /// `accepts`: as versões que o cliente fala (ADR-0031, decisão 2). **Ausente no pedido ⇒
    /// `[1]`** — um cliente v1, que não conhece o campo, fala só a v1, que é a verdade.
    Hello { client: String, accepts: Vec<u64> },
    Ping,
    Version,
    Status,
    Load { path: String, assume_integrity: bool },
    Unload,
    Play,
    Pause,
    Stop,
    Seek { to_ms: u64 },
    /// Passa a receber eventos assíncronos nesta ligação.
    Subscribe,
    /// **Duas fases.** Sem `confirm`, o daemon responde `confirmation_required` com um token
    /// de uso único; o cliente repete com ele.
    Shutdown { confirm: Option<String> },
}

impl Cmd {
    pub fn name(&self) -> &'static str {
        match self {
            Cmd::Hello { .. } => "hello",
            Cmd::Ping => "ping",
            Cmd::Version => "version",
            Cmd::Status => "status",
            Cmd::Load { .. } => "load",
            Cmd::Unload => "unload",
            Cmd::Play => "play",
            Cmd::Pause => "pause",
            Cmd::Stop => "stop",
            Cmd::Seek { .. } => "seek",
            Cmd::Subscribe => "subscribe",
            Cmd::Shutdown { .. } => "shutdown",
        }
    }
    /// Muda o estado do runtime? Usado pelo servidor para decidir o que enfileirar para o
    /// laço principal em vez de responder de imediato.
    pub fn touches_runtime(&self) -> bool {
        matches!(
            self,
            Cmd::Load { .. } | Cmd::Unload | Cmd::Play | Cmd::Pause | Cmd::Stop | Cmd::Seek { .. }
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub v: u64,
    pub id: u64,
    pub cmd: Cmd,
}

/// Erro de análise que **ainda sabe o `id`**, para a resposta poder ser correlacionada.
///
/// Sem isto, um pedido com `cmd` inválido receberia uma resposta sem `id` e o cliente ficaria
/// à espera para sempre do seu. O `id` é extraído **antes** de validar o resto.
#[derive(Debug, PartialEq)]
pub struct RequestError {
    pub id: Option<u64>,
    pub err: ProtoError,
}

fn bad(id: Option<u64>, code: &'static str, detail: impl Into<String>) -> RequestError {
    RequestError { id, err: ProtoError::new(code, detail) }
}

impl Request {
    /// Analisa uma linha numa ligação **ainda por negociar**, contra [`SUPORTADAS`].
    ///
    /// Atalho de [`Request::analisar`] para os testes do formato e para quem só precisa de
    /// validar uma linha de abertura. **Nunca entra em pânico.**
    pub fn from_line(line: &str) -> Result<Request, RequestError> {
        Request::analisar(line, EstadoDaLigacao::PorNegociar, SUPORTADAS)
    }

    /// Analisa uma linha **no estado da ligação**. **Nunca entra em pânico** — toda a entrada
    /// malformada vira `Err`.
    ///
    /// Duas fases. **O envelope** (`id`, `v`) primeiro, e o `v` é julgado contra o estado:
    ///
    /// - **por negociar** — só `v:1`. O `hello` viaja sempre no chão (ADR-0031, decisão 1), e
    ///   é isso que desfaz o ovo-e-galinha sem que o parser aceite um `v` arbitrário;
    /// - **vinculada a N** — só `v:N` (D-M1-2). Uma linha noutra versão, mesmo que suportada, é
    ///   `unsupported_version`: a ligação tem **um** dialecto, e o detalhe diz qual.
    ///
    /// Depois **o comando**.
    pub fn analisar(
        line: &str,
        estado: EstadoDaLigacao,
        suportadas: &[u64],
    ) -> Result<Request, RequestError> {
        let j = parse(line).map_err(|e| bad(None, code::BAD_REQUEST, e.to_string()))?;

        // `id` primeiro, para que qualquer erro seguinte já possa ser correlacionado.
        let id = j.get("id").and_then(|x| x.as_u64());

        let v = j
            .get("v")
            .and_then(|x| x.as_u64())
            .ok_or_else(|| bad(id, code::BAD_REQUEST, "falta `v`"))?;
        let esperada = estado.versao_de_resposta();
        if v != esperada.numero() {
            // A lista nomeada é **derivada** do conjunto suportado (ADR-0031, decisão 2), pelo
            // único formatador de listas de versões.
            let detalhe = match estado {
                EstadoDaLigacao::PorNegociar => format!(
                    "v={v} antes do hello; o hello e o que o antecede viajam sempre em v:1; \
                     este daemon aceita {}",
                    lista_json(suportadas)
                ),
                EstadoDaLigacao::Vinculada(b) => format!(
                    "v={v}; esta ligação está vinculada a v={}; este daemon aceita {}",
                    b.numero(),
                    lista_json(suportadas)
                ),
            };
            return Err(bad(id, code::UNSUPPORTED_VERSION, detalhe));
        }
        let id = id.ok_or_else(|| bad(None, code::BAD_REQUEST, "falta `id`"))?;
        let name = j
            .get("cmd")
            .and_then(|x| x.as_str())
            .ok_or_else(|| bad(Some(id), code::BAD_REQUEST, "falta `cmd`"))?;

        let args = j.get("args");
        let arg_str = |k: &str| args.and_then(|a| a.get(k)).and_then(|x| x.as_str());
        let arg_u64 = |k: &str| args.and_then(|a| a.get(k)).and_then(|x| x.as_u64());
        let arg_bool = |k: &str| {
            args.and_then(|a| a.get(k)).and_then(|x| match x {
                Json::Bool(b) => Some(*b),
                _ => None,
            })
        };

        let cmd = match name {
            "hello" => Cmd::Hello {
                client: j.get("client").and_then(|x| x.as_str()).unwrap_or("desconhecido").into(),
                accepts: accepts_do_pedido(j.get("accepts")).map_err(|d| {
                    bad(Some(id), code::BAD_REQUEST, d)
                })?,
            },
            "ping" => Cmd::Ping,
            "version" => Cmd::Version,
            "status" => Cmd::Status,
            "unload" => Cmd::Unload,
            "play" => Cmd::Play,
            "pause" => Cmd::Pause,
            "stop" => Cmd::Stop,
            "subscribe" => Cmd::Subscribe,
            "load" => {
                let path = arg_str("path")
                    .ok_or_else(|| bad(Some(id), code::INVALID_ARGS, "`load` exige args.path"))?;
                Cmd::Load {
                    path: path.to_string(),
                    assume_integrity: arg_bool("assume_integrity").unwrap_or(false),
                }
            }
            "seek" => {
                let to_ms = arg_u64("to_ms").ok_or_else(|| {
                    bad(Some(id), code::INVALID_ARGS, "`seek` exige args.to_ms inteiro >= 0")
                })?;
                Cmd::Seek { to_ms }
            }
            "shutdown" => Cmd::Shutdown {
                confirm: j.get("confirm").and_then(|x| x.as_str()).map(String::from),
            },
            outro => {
                return Err(bad(Some(id), code::UNKNOWN_COMMAND, format!("comando `{outro}`")))
            }
        };

        Ok(Request { v, id, cmd })
    }
}

/// O `accepts` de um `hello` (D-M1-5). **Ausente ⇒ `[1]`** (ADR-0031, decisão 2).
///
/// A **forma** é validada aqui e recusada com `bad_request`: tem de ser um array de inteiros
/// `>= 1`, com no máximo [`MAX_ACCEPTS`] entradas. A lista **vazia** é forma válida e não é
/// recusada aqui — a intersecção vazia é que a recusa, com `unsupported_version` (decisão 4).
fn accepts_do_pedido(campo: Option<&Json>) -> Result<Vec<u64>, String> {
    let Some(campo) = campo else {
        return Ok(vec![1]);
    };
    let Json::Arr(itens) = campo else {
        return Err("`accepts` tem de ser um array de inteiros >= 1".into());
    };
    if itens.len() > MAX_ACCEPTS {
        return Err(format!(
            "`accepts` tem {} entradas; o máximo é {MAX_ACCEPTS}",
            itens.len()
        ));
    }
    itens
        .iter()
        .map(|x| match x.as_u64() {
            Some(n) if n >= 1 => Ok(n),
            _ => Err("`accepts` tem de ser um array de inteiros >= 1".to_string()),
        })
        .collect()
}

// ── Resposta ─────────────────────────────────────────────────────────────────

// Os três emissores **exigem** a versão (ADR-0031, decisão 3): não há constante global por
// trás deles. Um daemon bilingue que respondesse `v:1` a um cliente v2 deixa de ser escrevível
// por esquecimento — teria de pedir a versão errada explicitamente.

/// Resposta de sucesso, com campos extra já serializados (`"chave":valor,…`).
pub fn ok_line(v: Versao, id: u64, extra: &[(&str, String)]) -> String {
    let v = v.numero();
    let mut s = format!(r#"{{"v":{v},"id":{id},"ok":true"#);
    for (k, v) in extra {
        s.push_str(&format!(r#","{}":{v}"#, escape(k)));
    }
    s.push('}');
    s
}

pub fn err_line(v: Versao, id: Option<u64>, e: &ProtoError) -> String {
    let v = v.numero();
    let id_s = match id {
        Some(i) => i.to_string(),
        None => "null".to_string(),
    };
    format!(
        r#"{{"v":{v},"id":{id_s},"ok":false,"error":{{"code":"{}","detail":"{}"}}}}"#,
        e.code,
        escape(&e.detail)
    )
}

/// Um evento assíncrono (só para quem fez `subscribe`). Não tem `id`: não responde a nada.
pub fn event_line(v: Versao, payload: &str) -> String {
    let v = v.numero();
    format!(r#"{{"v":{v},"async":true,"payload":{payload}}}"#)
}

/// String JSON pronta a embutir num campo de resposta.
pub fn jstr(s: &str) -> String {
    format!("\"{}\"", escape(s))
}

// ── Lado do cliente ──────────────────────────────────────────────────────────
//
// O `ledctl` e o `led-console-bin` escreviam `"v":1` à mão (7 sítios). Passam a construir as
// linhas aqui, com a versão **vinculada** da ligação — o mesmo formato que o servidor lê, e
// nenhum segundo codificador para divergir dele.

/// A linha de abertura: **sempre `v:1`** (ADR-0031, decisão 1), com o `accepts` derivado de
/// [`SUPORTADAS`] (decisão 2).
pub fn hello_line(id: u64, client: &str) -> String {
    format!(
        r#"{{"v":1,"id":{id},"cmd":"hello","client":"{}","accepts":{}}}"#,
        escape(client),
        accepts_json()
    )
}

/// A versão que o daemon vinculou, lida da resposta ao `hello` (D-M1-4).
///
/// O daemon **diz** a versão escolhida (`"protocol":N`); o cliente não recalcula o `max` por
/// sua conta — dois cálculos do mesmo facto podem divergir, uma leitura não. **Ausente ⇒ v1**:
/// um daemon anterior ao M1 não envia o campo, e esse daemon só fala a v1. Uma versão que este
/// cliente não fala é erro — nunca se segue em frente a adivinhar.
///
/// `suportadas` é o que o **cliente** fala ([`SUPORTADAS`] nos dois binários).
pub fn versao_do_hello(resposta: &str, suportadas: &[u64]) -> Result<Versao, String> {
    let j = parse(resposta).map_err(|e| format!("resposta ao hello ilegível: {e}"))?;
    if j.get("ok") != Some(&Json::Bool(true)) {
        return Err(format!("hello recusado: {resposta}"));
    }
    match j.get("protocol") {
        None => Ok(Versao::CHAO),
        Some(p) => {
            let n = p.as_u64().ok_or_else(|| format!("`protocol` inválido: {resposta}"))?;
            Versao::de(n, suportadas).ok_or_else(|| {
                format!(
                    "o daemon vinculou v={n}, que este cliente não fala ({})",
                    lista_json(suportadas)
                )
            })
        }
    }
}

/// Um pedido na versão **da ligação**. `resto` é um fragmento JSON já escapado, a começar por
/// vírgula (ex.: `,"args":{"to_ms":4000}`), ou vazio.
pub fn pedido_line(v: Versao, id: u64, cmd: &str, resto: &str) -> String {
    let v = v.numero();
    format!(r#"{{"v":{v},"id":{id},"cmd":"{}"{resto}}}"#, escape(cmd))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(s: &str) -> Result<Request, RequestError> {
        Request::from_line(s)
    }

    #[test]
    fn analisa_todos_os_comandos() {
        let casos: Vec<(&str, Cmd)> = vec![
            (r#"{"v":1,"id":1,"cmd":"hello","client":"ledctl/0.1"}"#, Cmd::Hello { client: "ledctl/0.1".into(), accepts: vec![1] }),
            (r#"{"v":1,"id":2,"cmd":"ping"}"#, Cmd::Ping),
            (r#"{"v":1,"id":3,"cmd":"version"}"#, Cmd::Version),
            (r#"{"v":1,"id":4,"cmd":"status"}"#, Cmd::Status),
            (r#"{"v":1,"id":5,"cmd":"load","args":{"path":"/s.lumyx","assume_integrity":true}}"#,
             Cmd::Load { path: "/s.lumyx".into(), assume_integrity: true }),
            (r#"{"v":1,"id":6,"cmd":"unload"}"#, Cmd::Unload),
            (r#"{"v":1,"id":7,"cmd":"play"}"#, Cmd::Play),
            (r#"{"v":1,"id":8,"cmd":"pause"}"#, Cmd::Pause),
            (r#"{"v":1,"id":9,"cmd":"stop"}"#, Cmd::Stop),
            (r#"{"v":1,"id":10,"cmd":"seek","args":{"to_ms":1500}}"#, Cmd::Seek { to_ms: 1500 }),
            (r#"{"v":1,"id":11,"cmd":"subscribe"}"#, Cmd::Subscribe),
            (r#"{"v":1,"id":12,"cmd":"shutdown"}"#, Cmd::Shutdown { confirm: None }),
            (r#"{"v":1,"id":13,"cmd":"shutdown","confirm":"tok"}"#, Cmd::Shutdown { confirm: Some("tok".into()) }),
        ];
        for (linha, esperado) in casos {
            let r = req(linha).unwrap_or_else(|e| panic!("{linha} → {e:?}"));
            assert_eq!(r.cmd, esperado, "{linha}");
        }
    }

    /// Os 11 comandos do GS3 estão todos cobertos — se alguém acrescentar um sem teste, esta
    /// contagem denuncia.
    #[test]
    fn os_onze_comandos_do_gs3_existem() {
        let nomes = [
            "hello", "ping", "version", "status", "load", "unload", "play", "pause", "stop",
            "seek", "subscribe", "shutdown",
        ];
        for n in nomes {
            let linha = format!(
                r#"{{"v":1,"id":1,"cmd":"{n}","args":{{"path":"/x","to_ms":0}}}}"#
            );
            assert!(req(&linha).is_ok(), "comando `{n}` não analisa");
        }
        assert_eq!(nomes.len(), 12, "11 do enunciado + o handshake `hello`");
    }

    #[test]
    fn versao_desconhecida_e_recusada_nao_degradada() {
        let e = req(r#"{"v":99,"id":5,"cmd":"ping"}"#).unwrap_err();
        assert_eq!(e.err.code, code::UNSUPPORTED_VERSION);
        assert_eq!(e.id, Some(5), "o id tem de sobreviver para o cliente correlacionar");
    }

    /// **Fatia 1-B** — a recusa por versão nomeia a lista **derivada** de `SUPORTADAS`.
    ///
    /// *Que falsidade este teste impede?* Que a mensagem volte a construir a lista a partir de
    /// um escalar e fique a mentir sobre o que o daemon aceita no dia em que
    /// `SUPORTADAS` ganhar uma versão.
    ///
    /// **Limite honesto:** com uma só versão suportada, «derivado» e «primeiro elemento escrito
    /// à mão» produzem **o mesmo texto** — este teste só discrimina sob a mutação
    /// `SUPORTADAS = &[1,2]`. É a mesma indistinguibilidade do ADR-0029 §8. O gate estrutural
    /// abaixo é que fecha a janela no estado de repouso.
    #[test]
    fn a_recusa_de_versao_nomeia_a_lista_derivada_de_suportadas() {
        assert!(!SUPORTADAS.is_empty(), "SUPORTADAS vazio tornaria este teste vacuoso");

        // Construído AQUI a partir da fonte, e deliberadamente **não** por `accepts_json()`:
        // chamá-la compararia a função consigo própria e passaria com qualquer valor.
        let esperado = format!(
            "[{}]",
            SUPORTADAS.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")
        );

        // Uma versão garantidamente fora do conjunto, seja ele qual for — para o teste
        // continuar a exercitar o ramo da recusa sob a mutação.
        let fora = SUPORTADAS.iter().max().expect("não vazio") + 1;
        let e = req(&format!(r#"{{"v":{fora},"id":7,"cmd":"ping"}}"#)).unwrap_err();

        assert_eq!(e.err.code, code::UNSUPPORTED_VERSION);
        assert!(
            e.err.detail.contains(&esperado),
            "a recusa tem de nomear a lista derivada de SUPORTADAS; detail={:?}, esperava conter {:?}",
            e.err.detail,
            esperado
        );
    }

    /// **Gate estrutural** — nenhuma lista de versões é escrita à mão, e nenhum emissor volta a
    /// ter uma constante global de versão por trás (ADR-0031, decisões 2 e 3). Discrimina
    /// **sempre**, incluindo com uma só versão, onde os testes comportamentais são cegos.
    ///
    /// Corta em `mod tests`: um gate não pode ser o sítio onde o proibido é escrito.
    #[test]
    fn nenhum_emissor_nem_lista_usa_versao_escrita_a_mao() {
        // Normalizado: no checkout Windows o `include_str!` traz `\r\n`.
        let fonte = include_str!("proto.rs").replace("\r\n", "\n");
        let producao = fonte.split("mod tests").next().expect("há código antes dos testes");

        // Extração não vazia (KB-012): os três emissores exigem `Versao` na assinatura.
        for f in ["pub fn ok_line(v: Versao,", "pub fn err_line(v: Versao,", "pub fn event_line(v: Versao,"] {
            assert!(producao.contains(f), "o emissor tem de exigir a versão: `{f}`");
        }
        assert!(
            !producao.contains(&["PROTOCOL", "_V"].concat()),
            "não há constante global de versão: a versão é da ligação"
        );
        // O único `"v":1` escrito é o do `hello_line` — o chão da decisão 1.
        assert_eq!(producao.matches(r#"{{"v":1,"#).count(), 1, "só o hello viaja em v:1 fixo");
    }

    const V2: &[u64] = &[1, 2];

    fn v(n: u64) -> Versao {
        Versao::de(n, &[1, 2, 3]).expect("versão de teste")
    }

    #[test]
    fn a_versao_e_a_maior_da_interseccao() {
        for (cliente, daemon, esperada) in [
            (&[1][..], &[1][..], 1),
            (&[1], &[1, 2], 1),
            (&[1, 2], &[1], 1),
            (&[1, 2], &[1, 2], 2),
            (&[2, 1], &[1, 2], 2),    // a ordem do cliente não conta
            (&[1, 3, 9], &[1, 2, 3], 3), // suporte não contíguo (ADR-0031, alternativa D)
        ] {
            assert_eq!(negociar(cliente, daemon), Ok(v(esperada)), "{cliente:?} ∩ {daemon:?}");
        }
    }

    #[test]
    fn sem_interseccao_a_recusa_nomeia_os_dois_conjuntos() {
        for cliente in [&[3, 4][..], &[]] {
            let e = negociar(cliente, V2).unwrap_err();
            assert_eq!(e.code, code::UNSUPPORTED_VERSION);
            assert!(e.detail.contains(&format!("cliente aceita {}", lista_json(cliente))), "{e:?}");
            assert!(e.detail.contains("daemon aceita [1,2]"), "{e:?}");
        }
    }

    /// Por negociar só se fala `v:1`; vinculada a N só se fala `v:N` (D-M1-2) — **mesmo** que a
    /// outra versão seja suportada. O `id` sobrevive em todas as recusas.
    #[test]
    fn o_v_da_linha_e_julgado_pelo_estado_da_ligacao() {
        use EstadoDaLigacao::{PorNegociar, Vinculada};
        for (estado, aceite) in [(PorNegociar, 1), (Vinculada(v(1)), 1), (Vinculada(v(2)), 2)] {
            for n in 0..4 {
                let r = Request::analisar(&format!(r#"{{"v":{n},"id":5,"cmd":"ping"}}"#), estado, V2);
                if n == aceite {
                    assert!(r.is_ok(), "{estado:?} v={n}: {r:?}");
                } else {
                    let e = r.unwrap_err();
                    assert_eq!((e.err.code, e.id), (code::UNSUPPORTED_VERSION, Some(5)), "{estado:?} v={n}");
                    assert!(e.err.detail.contains("[1,2]"), "{e:?}");
                }
            }
        }
    }

    #[test]
    fn accepts_malformado_e_bad_request_com_o_id() {
        let cheio = |n: usize| format!("[{}]", vec!["1"; n].join(","));
        for mau in ["1", "null", r#""1""#, "{}", "[0]", "[-1]", "[1.5]", r#"["1"]"#, "[1,null]", &cheio(MAX_ACCEPTS + 1)] {
            let e = req(&format!(r#"{{"v":1,"id":8,"cmd":"hello","accepts":{mau}}}"#)).unwrap_err();
            assert_eq!((e.err.code, e.id), (code::BAD_REQUEST, Some(8)), "accepts={mau}");
        }
        // Os limites do lado de dentro: 16 entradas e a lista vazia têm forma válida.
        for (bom, n) in [(cheio(MAX_ACCEPTS), MAX_ACCEPTS), ("[]".to_string(), 0)] {
            let r = req(&format!(r#"{{"v":1,"id":8,"cmd":"hello","accepts":{bom}}}"#)).unwrap();
            assert!(matches!(r.cmd, Cmd::Hello { ref accepts, .. } if accepts.len() == n), "{r:?}");
        }
    }

    #[test]
    fn o_cliente_le_a_versao_vinculada_e_fala_nela() {
        let resp = |extra: &str| format!(r#"{{"v":1,"id":1,"ok":true{extra}}}"#);
        assert_eq!(versao_do_hello(&resp(""), V2), Ok(Versao::CHAO), "daemon anterior ao M1");
        assert_eq!(versao_do_hello(&resp(r#","protocol":2"#), V2), Ok(v(2)));
        for mau in [resp(r#","protocol":3"#), resp(r#","protocol":"2""#), r#"{"v":1,"id":1,"ok":false}"#.into(), "lixo".into()] {
            assert!(versao_do_hello(&mau, V2).is_err(), "{mau}");
        }

        let l = pedido_line(v(2), 9, "seek", r#","args":{"to_ms":4}"#);
        let r = Request::analisar(&l, EstadoDaLigacao::Vinculada(v(2)), V2).unwrap();
        assert_eq!(r, Request { v: 2, id: 9, cmd: Cmd::Seek { to_ms: 4 } });

        let h = req(&hello_line(1, r#"a"b"#)).unwrap();
        assert_eq!(h.cmd, Cmd::Hello { client: r#"a"b"#.into(), accepts: SUPORTADAS.to_vec() });
    }

    #[test]
    fn comando_desconhecido_preserva_o_id() {
        let e = req(r#"{"v":1,"id":42,"cmd":"autodestruir"}"#).unwrap_err();
        assert_eq!(e.err.code, code::UNKNOWN_COMMAND);
        assert_eq!(e.id, Some(42));
    }

    #[test]
    fn args_invalidos_sao_recusados_com_codigo_proprio() {
        for (linha, c) in [
            (r#"{"v":1,"id":1,"cmd":"seek"}"#, code::INVALID_ARGS),
            (r#"{"v":1,"id":1,"cmd":"seek","args":{"to_ms":-5}}"#, code::INVALID_ARGS),
            (r#"{"v":1,"id":1,"cmd":"seek","args":{"to_ms":1.5}}"#, code::INVALID_ARGS),
            (r#"{"v":1,"id":1,"cmd":"load"}"#, code::INVALID_ARGS),
            (r#"{"v":1,"id":1,"cmd":"load","args":{"path":123}}"#, code::INVALID_ARGS),
        ] {
            let e = req(linha).unwrap_err();
            assert_eq!(e.err.code, c, "{linha}");
        }
    }

    #[test]
    fn lixo_nao_entra_em_panico_e_da_bad_request() {
        for s in ["", "{", "nao json", r#"{"v":1}"#, r#"{"id":1,"cmd":"ping"}"#] {
            let e = req(s).unwrap_err();
            assert!(
                e.err.code == code::BAD_REQUEST || e.err.code == code::UNSUPPORTED_VERSION,
                "{s} → {:?}",
                e.err
            );
        }
    }

    #[test]
    fn respostas_sao_json_valido_de_uma_linha() {
        let linhas = vec![
            ok_line(Versao::CHAO, 1, &[]),
            ok_line(Versao::CHAO, 2, &[("state", jstr("playing")), ("position_ms", "1234".into())]),
            err_line(Versao::CHAO, Some(3), &ProtoError::new(code::UNKNOWN_COMMAND, "x")),
            err_line(Versao::CHAO, None, &ProtoError::new(code::BAD_REQUEST, "aspas \" e \n newline")),
            event_line(Versao::CHAO, r#"{"event":"reached_end"}"#),
        ];
        for l in &linhas {
            assert!(!l.contains('\n'), "uma mensagem por LINHA: {l}");
            let j = crate::json::parse(l).unwrap_or_else(|e| panic!("{l} → {e}"));
            assert_eq!(j.get("v").unwrap().as_u64(), Some(Versao::CHAO.numero()));
        }
    }

    #[test]
    fn detalhe_com_aspas_nao_quebra_a_resposta() {
        let l = err_line(Versao::CHAO, Some(1), &ProtoError::new(code::BAD_REQUEST, r#"a "b" \ c"#));
        let j = crate::json::parse(&l).unwrap();
        assert_eq!(j.get("error").unwrap().get("detail").unwrap().as_str(), Some(r#"a "b" \ c"#));
    }

    #[test]
    fn touches_runtime_separa_transporte_de_consulta() {
        assert!(Cmd::Play.touches_runtime());
        assert!(Cmd::Seek { to_ms: 0 }.touches_runtime());
        assert!(!Cmd::Ping.touches_runtime());
        assert!(!Cmd::Status.touches_runtime(), "status é leitura, não passa pela fila");
        assert!(!Cmd::Subscribe.touches_runtime());
    }
}

#[cfg(test)]
mod contrato_id_nulo {
    use super::*;
    use crate::json::parse;

    /// Uma recusa não-atribuível é uma **resposta**, não um evento — e o que a torna
    /// distinguível é a *presença da chave* `id`, não o seu valor.
    ///
    /// O `ledctl` e o `led-console-bin` decidem com `parse(l).get("id").is_some()`. Num
    /// `{"id":null,…}` isso devolve `Some(Json::Null)` — logo, resposta. Se `err_line`
    /// alguma vez passasse a **omitir** a chave em vez de a pôr a `null`, os dois clientes
    /// passariam a lê-la como evento assíncrono e ficariam à espera para sempre de uma
    /// resposta que já tinha passado. Este teste é o que impede essa mudança silenciosa.
    #[test]
    fn id_nulo_continua_a_ser_uma_resposta_e_nao_um_evento() {
        let l = err_line(Versao::CHAO, None, &ProtoError::new(code::BAD_REQUEST, "linha demasiado longa"));
        let j = parse(&l).expect("a recusa tem de ser JSON válido");

        assert!(
            j.get("id").is_some(),
            "a chave `id` tem de EXISTIR (mesmo a null), senão o cliente lê isto como evento: {l}"
        );
        assert_eq!(j.get("id"), Some(&Json::Null), "e o seu valor é null: {l}");

        // O contraste que dá sentido ao anterior: um evento **não tem** a chave.
        let ev = event_line(Versao::CHAO, r#"{"event":"position_changed"}"#);
        let je = parse(&ev).expect("evento válido");
        assert!(je.get("id").is_none(), "um evento não pode ter a chave `id`: {ev}");
    }
}
