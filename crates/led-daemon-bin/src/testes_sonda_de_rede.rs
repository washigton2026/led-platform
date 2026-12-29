//! TD-040 adenda 4 (P-a) — os 7 testes do TD-029/TD-040 que, pelo laço real, ABREM saídas de rede com uma sonda
//! INJETADA. Vieram do `tests/sonda_de_rede.rs` (decisão do proprietário de 2026-12-07): fora do `cfg(test)` deste crate
//! a prova emitida por uma sonda injetada é recusada no `OutputManager::open`, por isso só um teste UNITÁRIO os pode
//! correr. O alvo é 192.0.2.10 (TEST-NET-1, RFC 5737) — exceção declarada à regra «só loopback», com este e o
//! `tests/sonda_de_rede.rs` como os únicos fontes com TEST-NET-1 (gate `so_o_sonda_de_rede_usa_test_net_1`). O módulo é
//! `#[cfg(all(test, unix))]` (lib.rs): UDS, como no ficheiro de origem.

#![cfg(all(test, unix))]
// (o `mod` no lib.rs tem o mesmo `cfg`; aqui fica também no ficheiro, para os estruturais que leem `src/` o saltarem)

use led_core::PixelColor;
use led_daemon::ShowRuntime;
use crate::preflight::{DevicePresence, Presence};
use crate::run::{run_com, run_with_control_com};
use crate::{descriptor_from_path, Config, ControlPlane, Integrity, Journal, Server, SystemPacer};
use led_hal::{NetworkPolicyError, WifiBlockGuard};
use led_show_recorder::{ShowRecord, ShowWriter};
use std::io::{BufRead, BufReader, Write};
use std::net::IpAddr;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const ALVO: &str = "192.0.2.10";
const PRESET: &str = "esp32-poe-wled-ddp";

/// **TD-040 (Q6, Q8 (i)): a guarda é sempre a `WifiBlockGuard`**, com a sonda injetada por `com_comandos`: o
/// `networksetup` injetado devolve o resultado do caso (o `probe_macos_com` propaga-o sem o tocar) e `Ok(())` é só cabo, zero
/// portas Wi-Fi. Substitui as antigas guardas falsas (`SondaFalhada`, `WifiAtivo`, `SondaOk`, `GuardaFixa`,
/// `GuardaEmSequencia`, `SondaFalhadaReal`) com os MESMOS payloads; o nome passa a ser o da guarda injetada.
fn injetada(r: Result<(), NetworkPolicyError>) -> WifiBlockGuard {
    WifiBlockGuard::com_comandos(Arc::new(move || r.clone().map(|()| "Hardware Port: Ethernet\nDevice: en1\n".into())), Arc::new(|_: &str| Some((true, "\tstatus: active\n\ttype: Ethernet\n".into()))))
}

/// O nome da guarda injetada por comandos (led-hal).
const INJETADA: &str = "WifiBlockGuard [sonda injetada: comandos macOS]";

/// Uma guarda injetada com vida `'static` (o laço do daemon corre noutra thread).
fn estatica(r: Result<(), NetworkPolicyError>) -> &'static WifiBlockGuard {
    Box::leak(Box::new(injetada(r)))
}

/// A sonda falhada, com aspas e barra de propósito: o erro do SO chega ao journal ESCAPADO (MC8a).
fn falhada() -> &'static WifiBlockGuard {
    estatica(Err(NetworkPolicyError::ProbeFailed {
        probe: "sysfs /sys/class/net",
        error: r#"read_dir "/sys/class/net": permission denied \ eacces"#.into(),
    }))
}

fn ok() -> &'static WifiBlockGuard {
    estatica(Ok(()))
}

struct Presente;
impl DevicePresence for Presente {
    fn probe(&self, _: IpAddr) -> Presence {
        Presence::AllPresent
    }
    fn name(&self) -> &'static str {
        "presente"
    }
}

/// Um `Write` partilhado: o laço corre noutra thread e o teste lê o journal no fim.
#[derive(Clone, Default)]
struct Buf(Arc<Mutex<Vec<u8>>>);
impl Write for Buf {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Buf {
    fn texto(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

fn escrever(nome: &str) -> String {
    let path = std::env::temp_dir().join(format!("{}-{nome}", std::process::id()));
    let mut w = ShowWriter::new(std::fs::File::create(&path).unwrap(), 4).unwrap();
    for i in 0..4u64 {
        w.write_frame(&ShowRecord {
            timestamp_ms: i * 25,
            pixels: vec![PixelColor { r: 1, g: 2, b: 3 }; 4],
            audio: None,
        })
        .unwrap();
    }
    w.flush().unwrap();
    path.to_str().unwrap().to_string()
}

fn cfg(assume_no_wifi: bool, autoplay: bool) -> Config {
    Config {
        tick_ms: 25,
        max_ticks: None,
        autoplay,
        exit_on_finish: false,
        integrity: Integrity::AssumedByOperator,
        output: vec![ALVO.to_string()],
        profile: Some(PRESET.to_string()),
        assume_no_wifi: crate::preflight::AssumeNoWifi::da_linha_de_comando(if assume_no_wifi { &["--assume-no-wifi"][..] } else { &[][..] }),
    }
}

fn contar(journal: &str, notice: &str) -> usize {
    journal.matches(&format!(r#""notice":"{notice}""#)).count()
}

/// Sobe o laço real com as sondas injetadas e um servidor UDS; devolve o que é preciso para
/// falar com ele e para o parar.
struct Daemon {
    sock: std::path::PathBuf,
    flag: Arc<AtomicBool>,
    journal: Buf,
    laco: Option<std::thread::JoinHandle<()>>,
}

impl Daemon {
    fn subir(nome: &str, c: Config, inicial: Option<String>) -> Self {
        Self::subir_com(nome, c, inicial, falhada())
    }

    fn subir_com(
        nome: &str,
        c: Config,
        inicial: Option<String>,
        guarda: &'static WifiBlockGuard,
    ) -> Self {
        Self::subir_com_presenca(nome, c, inicial, guarda, &Presente)
    }

    fn subir_com_presenca(
        nome: &str,
        c: Config,
        inicial: Option<String>,
        guarda: &'static WifiBlockGuard,
        presenca: &'static (dyn DevicePresence + Sync),
    ) -> Self {
        let sock = std::env::temp_dir().join(format!("lumyx-td029-{nome}-{}.sock", std::process::id()));
        let flag = Arc::new(AtomicBool::new(false));
        let cp = ControlPlane::new(Arc::clone(&flag));
        Server::bind(&sock).expect("bind").spawn(Arc::clone(&cp));
        let journal = Buf::default();
        let (j, f) = (journal.clone(), Arc::clone(&flag));
        let laco = std::thread::spawn(move || {
            let mut rt = ShowRuntime::new();
            let inicial = inicial.map(|p| {
                let d = descriptor_from_path(&p, led_daemon::ShowId(1)).expect("show");
                (p, d)
            });
            let mut pacer = SystemPacer::new();
            let mut jn = Journal::new(j);
            run_with_control_com(&mut rt, inicial, &c, &mut pacer, &mut jn, &f, &cp, guarda, presenca);
        });
        Daemon { sock, flag, journal, laco: Some(laco) }
    }

    fn cliente(&self) -> (UnixStream, BufReader<UnixStream>) {
        let fim = Instant::now() + Duration::from_secs(5);
        let s = loop {
            match UnixStream::connect(&self.sock) {
                Ok(s) => break s,
                Err(_) if Instant::now() < fim => std::thread::yield_now(),
                Err(e) => panic!("socket {}: {e}", self.sock.display()),
            }
        };
        let r = BufReader::new(s.try_clone().unwrap());
        (s, r)
    }

    fn parar(mut self) -> String {
        self.flag.store(true, Ordering::SeqCst);
        self.laco.take().unwrap().join().unwrap();
        self.journal.texto()
    }
}

fn pedir(s: &mut UnixStream, r: &mut BufReader<UnixStream>, linha: &str) -> String {
    writeln!(s, "{linha}").unwrap();
    s.flush().unwrap();
    // Eventos assíncronos não têm `id`: salta-os até chegar a resposta.
    loop {
        let mut l = String::new();
        r.read_line(&mut l).unwrap();
        if l.contains(r#""id":"#) {
            return l.trim().to_string();
        }
    }
}

fn load(path: &str, id: u32) -> String {
    format!(r#"{{"v":1,"id":{id},"cmd":"load","args":{{"path":"{path}","assume_integrity":true}}}}"#)
}

/// **D2(a) + D4 — cada `load` por IPC com o override deixa o seu próprio evento.** Dois
/// `load` seguidos ⇒ dois `network_assumed_by_operator` no journal, cada um com a causa. Se
/// o caminho IPC voltar a deitar fora as notices, este teste fica vermelho.
#[test]
fn dois_loads_ipc_com_override_deixam_dois_eventos_no_journal() {
    let show = escrever("td029-ipc.lumyx");
    let d = Daemon::subir("ipc", cfg(true, false), None);
    let (mut s, mut r) = d.cliente();
    pedir(&mut s, &mut r, r#"{"v":1,"id":1,"cmd":"hello","client":"teste"}"#);
    // Um subscritor ligado ANTES do load: o fio de eventos não ganha nada (D4 «sem mudar o fio», MW8a).
    let (mut sub, mut rsub) = d.cliente();
    pedir(&mut sub, &mut rsub, r#"{"v":1,"id":1,"cmd":"hello","client":"sub"}"#);
    pedir(&mut sub, &mut rsub, r#"{"v":1,"id":2,"cmd":"subscribe"}"#);
    let r1 = pedir(&mut s, &mut r, &load(&show, 2));
    assert!(r1.contains(r#""ok":true"#), "com --assume-no-wifi o load arma: {r1}");
    // A resposta ao load tem a forma EXATA de sempre — nenhum campo novo no fio (MW8b).
    assert!(casa(&r1, r#"{"v":1,"id":2,"ok":true,"state":"@","position_ms":#,"events":#}"#), "resposta do load: {r1}");
    // O subscritor recebe os eventos do load (até ao show_loaded) e NADA de pré-voo.
    sub.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    loop {
        let mut l = String::new();
        rsub.read_line(&mut l).expect("evento do load no subscritor");
        assert!(!l.contains("notice") && !l.contains("network") && !l.contains("devices"),
                "o fio de eventos ganhou uma linha de pré-voo (MW8a): {l}");
        if l.contains("show_loaded") { break; }
    }
    let u = pedir(&mut s, &mut r, r#"{"v":1,"id":3,"cmd":"unload"}"#);
    assert!(u.contains(r#""ok":true"#), "unload: {u}");
    let r2 = pedir(&mut s, &mut r, &load(&show, 4));
    assert!(r2.contains(r#""ok":true"#), "segundo load: {r2}");
    let j = d.parar();
    assert!(j.contains(r#""event":"show_unloaded""#), "premissa: o unload aparece:\n{j}");
    formato_jsonl_exato(&j); // inclui o show_unloaded do unload IPC (MC7c)

    assert_eq!(
        contar(&j, "network_assumed_by_operator"),
        2,
        "um evento POR pré-voo que usa o override, não um por processo.\n  journal:\n{j}"
    );
    for linha in j.lines().filter(|l| l.contains("network_assumed_by_operator")) {
        assert!(
            linha.contains("sysfs /sys/class/net") && linha.contains("permission denied"),
            "cada evento tem de registar a causa da falha da sonda: {linha}"
        );
        assert!(linha.contains("NAO verificado"), "o override diz que NÃO verificou (MP8c): {linha}");
    }
}

/// **O caminho do arranque (show inicial + autoplay) regista o mesmo evento.**
#[test]
fn arranque_com_override_regista_o_evento() {
    let show = escrever("td029-arranque.lumyx");
    let d = Daemon::subir("arranque", cfg(true, true), Some(show));
    // Espera causal: o evento do pré-voo do arranque é escrito antes do primeiro tick.
    let fim = Instant::now() + Duration::from_secs(5);
    while contar(&d.journal.texto(), "network_assumed_by_operator") == 0 && Instant::now() < fim {
        std::thread::yield_now();
    }
    esperar_ticks(&d, 10);
    let j = d.parar();
    assert_eq!(contar(&j, "network_assumed_by_operator"), 1, "journal:\n{j}");
    // Com play até ao fim: os eventos de tick também no formato exato (MC6h).
    assert!(j.contains(r#""event":"position_changed""#) && j.contains(r#""event":"reached_end""#), "premissa:\n{j}");
    formato_jsonl_exato(&j);
    // Controlo positivo do oráculo `armou_ou_tocou`: com a flag o mesmo arranque arma e toca.
    assert!(armou_ou_tocou(&j), "com a flag e a sonda falhada o arranque toca:\n{j}");
}

/// O arranque (pré-voo + Arm + Play) corre inteiro ANTES do laço, que é onde o `parar` é visto;
/// o encerramento escreve SEMPRE a linha final `"notice":"state"`. Por isso, depois do `parar`,
/// o estado final diz se o arranque armou — sem esperar por relógio. Dois oráculos que NÃO servem:
/// o `status` (antes do 1.º tick publicado responde o instantâneo por omissão, `idle`) e os eventos
/// `transitioned` (neste caminho o Arm/Play do arranque não os escreve no journal).
/// Espera (causal, com prazo) que o laço publique pelo menos `n` ticks — o `status` só conta
/// ticks que o laço correu. Assim o oráculo vê também o que o laço faz DEPOIS do arranque
/// (falsificador ronda 2, MG1: armar e tocar no 1.º tick escapava a quem parava logo).
fn esperar_ticks(d: &Daemon, n: u64) {
    let (mut s, mut r) = d.cliente();
    pedir(&mut s, &mut r, r#"{"v":1,"id":1,"cmd":"hello","client":"teste"}"#);
    let fim = Instant::now() + Duration::from_secs(5);
    loop {
        let st = pedir(&mut s, &mut r, r#"{"v":1,"id":2,"cmd":"status"}"#);
        let ticks = st.split(r#""ticks":"#).nth(1).and_then(|t| t.split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|t| t.parse::<u64>().ok()).unwrap_or(0);
        if ticks >= n {
            return;
        }
        assert!(Instant::now() < fim, "o laço não chegou a {n} ticks: {st}");
        std::thread::yield_now();
    }
}

fn armou_ou_tocou(j: &str) -> bool {
    let fim = j.lines().rev().find(|l| l.contains(r#""notice":"state""#)).expect("linha final de estado");
    !fim.contains(r#""state":"loaded""#)
}

/// Uma linha de notice tem EXATAMENTE `{"t_ms":N,"notice":"X","detail":"…"}` — o formato do
/// `notice_to_json`, sem campos novos (D4). Devolve o nome da notice, ou `None` se a forma for outra.
fn notice_exata(linha: &str) -> Option<&str> {
    let resto = linha.strip_prefix(r#"{"t_ms":"#)?;
    let n = resto.find(|c: char| !c.is_ascii_digit())?;
    if resto.starts_with('0') && n > 1 {
        return None; // zeros à esquerda: o notice_to_json nunca os escreve (MC7b)
    }
    let resto = resto[n..].strip_prefix(r#","notice":""#)?;
    let fim_nome = resto.find('"')?;
    let (nome, resto) = resto.split_at(fim_nome);
    let detalhe = resto.strip_prefix(r#"","detail":""#)?.strip_suffix(r#""}"#)?;
    // Dentro do detalhe, toda a aspa tem de vir escapada: uma aspa crua é outro campo.
    let cruas = detalhe.match_indices('"').filter(|(i, _)| !detalhe[..*i].ends_with('\\')).count();
    (n > 0 && cruas == 0).then_some(nome)
}

/// **D4 — o caminho IPC escreve TODAS as notices do pré-voo, e no formato exato.** Não só as de
/// rede: `devices_checked` também tem de chegar (MC2). E nenhuma linha de notice do pré-voo pode
/// ganhar um campo (MC3, p.ex. `"via":"ipc"`).
#[test]
fn o_load_ipc_escreve_todas_as_notices_do_pre_voo_no_formato_exato() {
    let show = escrever("td029-ipc-formato.lumyx");
    let d = Daemon::subir("ipc-formato", cfg(true, false), None);
    let (mut s, mut r) = d.cliente();
    pedir(&mut s, &mut r, r#"{"v":1,"id":1,"cmd":"hello","client":"teste"}"#);
    let resp = pedir(&mut s, &mut r, &load(&show, 2));
    assert!(resp.contains(r#""ok":true"#), "{resp}");
    let j = d.parar();

    assert_eq!(contar(&j, "devices_checked"), 1, "a notice de presença também vem do load IPC:\n{j}");
    let do_pre_voo = ["network_assumed_by_operator", "devices_checked"];
    let mut vistas = 0;
    for linha in j.lines().filter(|l| do_pre_voo.iter().any(|n| l.contains(&format!(r#""notice":"{n}""#)))) {
        let nome = notice_exata(linha).unwrap_or_else(|| panic!("formato diferente do notice_to_json: {linha}"));
        assert!(do_pre_voo.contains(&nome), "{linha}");
        vistas += 1;
    }
    assert_eq!(vistas, 2, "uma linha por notice do pré-voo:\n{j}");
    formato_jsonl_exato(&j);
}

/// `linha` casa EXATAMENTE com `tpl`, onde `#` = um ou mais dígitos e `@` = uma ou mais letras
/// minúsculas/`_`. Comparação da linha inteira: um espaço, um campo a mais ou uma ordem diferente
/// reprovam (falsificador ronda 6, MC6g: um extrator de chaves deixava passar `"x" :1`).
fn casa(linha: &str, tpl: &str) -> bool {
    let (l, t) = (linha.as_bytes(), tpl.as_bytes());
    let (mut i, mut k) = (0, 0);
    while k < t.len() {
        match t[k] {
            b'#' => {
                let ini = i;
                while i < l.len() && l[i].is_ascii_digit() { i += 1; }
                // Um u64 formatado com `{}`: pelo menos um dígito e sem zeros à esquerda (MC7b).
                if i == ini || (l[ini] == b'0' && i - ini > 1) { return false; }
            }
            b'@' => {
                let ini = i;
                while i < l.len() && (l[i].is_ascii_lowercase() || l[i] == b'_') { i += 1; }
                if i == ini { return false; }
            }
            c => {
                if i >= l.len() || l[i] != c { return false; }
                i += 1;
            }
        }
        k += 1;
    }
    i == l.len()
}

/// D4 «mesmo formato, zero campos/tipos novos», aplicado a TODA a linha do JSONL: notice com nome
/// conhecido e forma exata do `notice_to_json`, a linha final do `state_to_json`, ou um evento com
/// a forma exata do `event_to_json` para o seu tipo.
fn formato_jsonl_exato(j: &str) {
    const CONHECIDAS: &[&str] = &[
        "mode", "profile", "output_open", "output_error", "output_failed", "load_refused",
        "arm_refused", "play_refused", "integrity_assumed", "started", "shutdown", "log_write_failed",
        "network_checked", "network_local", "network_refused", "network_unverified",
        "network_probe_failed", "network_assumed_by_operator", "network_override_unused",
        "devices_checked", "devices_missing", "devices_unverified", "preflight_vacuous",
    ];
    const EVENTOS: &[&str] = &[
        r#"{"t_ms":#,"event":"transitioned","from":"@","to":"@"}"#,
        r#"{"t_ms":#,"event":"show_loaded","show_id":#}"#,
        r#"{"t_ms":#,"event":"show_unloaded","show_id":#}"#,
        r#"{"t_ms":#,"event":"position_changed","ms":#,"cause":"@"}"#,
        r#"{"t_ms":#,"event":"reached_end"}"#,
        r#"{"t_ms":#,"event":"faulted","code":"@"}"#,
        r#"{"t_ms":#,"event":"fault_cleared"}"#,
        r#"{"t_ms":#,"notice":"state","state":"@","position_ms":#}"#,
    ];
    assert!(!j.is_empty(), "premissa: há journal");
    for linha in j.lines() {
        if EVENTOS.iter().any(|t| casa(linha, t)) {
            continue;
        }
        let nome = notice_exata(linha).unwrap_or_else(|| panic!("linha fora dos formatos do journal (D4): {linha}"));
        assert!(CONHECIDAS.contains(&nome), "tipo de notice novo no journal: {linha}");
    }
}

/// **Modo CLI (`run`, sem `--socket`), sem a flag e com a sonda falhada: não arma.** O `run` e o
/// `run_with_control` são os dois chamadores do pré-voo (accept R5, item 3); até à ronda 2 do
/// falsificador só o segundo tinha teste (MA1R: forçar o override aqui deixava a suite verde).
fn correr_cli(nome: &str, assume_no_wifi: bool, guarda: &WifiBlockGuard) -> String {
    correr_cli_com_outcome(nome, assume_no_wifi, guarda).0
}

fn correr_cli_com_outcome(
    nome: &str,
    assume_no_wifi: bool,
    guarda: &WifiBlockGuard,
) -> (String, crate::Outcome) {
    let show = escrever(nome);
    let d = descriptor_from_path(&show, led_daemon::ShowId(1)).expect("show");
    let mut c = cfg(assume_no_wifi, true);
    c.max_ticks = Some(3);
    let buf = Buf::default();
    let mut jn = Journal::new(buf.clone());
    let mut rt = ShowRuntime::new();
    let mut pacer = SystemPacer::new();
    let parar = AtomicBool::new(false);
    let o = run_com(&mut rt, &show, d, &c, &mut pacer, &mut jn, &parar, guarda, &Presente);
    (buf.texto(), o)
}

/// **D2(b) pelo LAÇO, nos dois caminhos** (MC8: filtrar `network_override_unused` no laço
/// passava — só a função pura o provava): flag + sonda que verifica ⇒ o aviso «sem efeito» fica
/// no journal no modo CLI e em cada `load` IPC.
#[test]
fn flag_com_sonda_ok_deixa_o_aviso_sem_efeito_no_journal_nos_dois_caminhos() {
    let j = correr_cli("td029-cli-ok.lumyx", true, ok());
    assert_eq!(contar(&j, "network_override_unused"), 1, "modo CLI:\n{j}");
    let show = escrever("td029-ipc-ok.lumyx");
    let d = Daemon::subir_com("ipc-ok", cfg(true, false), None, ok());
    let (mut s, mut r) = d.cliente();
    pedir(&mut s, &mut r, r#"{"v":1,"id":1,"cmd":"hello","client":"teste"}"#);
    let resp = pedir(&mut s, &mut r, &load(&show, 2));
    assert!(resp.contains(r#""ok":true"#), "{resp}");
    // As notices do load são escritas ANTES da resposta: contar já, um por load (MC8d).
    assert_eq!(contar(&d.journal.texto(), "network_override_unused"), 1, "depois do 1.º load");
    pedir(&mut s, &mut r, r#"{"v":1,"id":3,"cmd":"unload"}"#);
    let resp = pedir(&mut s, &mut r, &load(&show, 4));
    assert!(resp.contains(r#""ok":true"#), "{resp}");
    let j = d.parar();
    assert_eq!(contar(&j, "network_override_unused"), 2, "um por load IPC (MC8c):\n{j}");
    // O terceiro caminho: o arranque do modo --socket (MC8b).
    let show = escrever("td029-arranque-ok.lumyx");
    let d = Daemon::subir_com("arranque-ok", cfg(true, true), Some(show), ok());
    esperar_ticks(&d, 10);
    let j = d.parar();
    assert_eq!(contar(&j, "network_override_unused"), 1, "arranque com --socket:\n{j}");
    formato_jsonl_exato(&j);
}

/// O que cada variante × flag TEM de fazer — escrito à mão (D1–D3, ADR-0005), não recalculado
/// pelo decisor: comparar com `decidir_rede` era tautológico (ronda 11).
fn arma_esperado(r: &Result<(), NetworkPolicyError>, flag: bool) -> bool {
    match r {
        Ok(()) => true,
        Err(NetworkPolicyError::WifiActive { .. }) => false,
        // TD-040 (Q4): a D1 alterada — sem sonda bloqueia; o override afirma.
        Err(NetworkPolicyError::ProbeUnavailable { .. }) => flag,
        Err(NetworkPolicyError::ProbeFailed { .. }) => flag,
    }
}

/// **O EFEITO no binário, caso a caso, com os payloads e os nomes de guarda REAIS** (ronda 11:
/// N1, N2, N3, N4, N5, N8, N9), nos dois caminhos de produção que correm o pré-voo — modo CLI
/// (`run_com`) e `load` por IPC: arma sse a tabela escrita à mão o diz.
#[test]
fn o_efeito_no_cli_e_no_ipc_segue_a_tabela_com_textos_e_nomes_reais() {
    let mut resultados: Vec<Result<(), NetworkPolicyError>> = vec![Ok(())];
    for i in [vec!["en0"], vec!["wlan0"], vec!["wlx00c0ca123456"]] {
        resultados.push(Err(NetworkPolicyError::WifiActive { interfaces: i.iter().map(|s| s.to_string()).collect() }));
    }
    resultados.push(Err(NetworkPolicyError::ProbeUnavailable {
        reason: "unsupported platform 'freebsd' — WiFi check not implemented".into(),
    }));
    for (pr, er) in [
        ("networksetup -listallhardwareports", "exit status exit status: 1"),
        ("sysfs /sys/class/net", "/sys/class/net not found"),
        ("sysfs /sys/class/net", "read_dir: Permission denied (os error 13)"),
    ] {
        resultados.push(Err(NetworkPolicyError::ProbeFailed { probe: pr, error: er.into() }));
    }
    // Até ao TD-040: 2 nomes (o real e um de teste). Com `&WifiBlockGuard` concreto (Q6) o nome não varia por tipo.
    let nomes = [INJETADA];
    let show = escrever("td029-tabela.lumyx");
    let mut casos = 0;
    for (n, r) in resultados.into_iter().enumerate() {
        for flag in [false, true] {
            let esperado = arma_esperado(&r, flag);
            let nome = nomes[(n + flag as usize) % nomes.len()];
            let guarda = estatica(r.clone());
            assert_eq!(led_hal::NetworkGuard::name(guarda), nome, "premissa: o nome da guarda injetada");
            // Modo CLI.
            let (j, o) = correr_cli_com_outcome(&format!("td029-tab-{n}-{flag}.lumyx"), flag, guarda);
            let armou = o.reason != crate::ExitReason::NeverStarted;
            assert_eq!(armou, esperado, "CLI: {r:?} guarda={nome} flag={flag} → {o:?}\n{j}");
            // load por IPC.
            let d = Daemon::subir_com(&format!("tab-{n}-{flag}"), cfg(flag, false), None, guarda);
            let (mut s, mut rd) = d.cliente();
            pedir(&mut s, &mut rd, r#"{"v":1,"id":1,"cmd":"hello","client":"teste"}"#);
            let resp = pedir(&mut s, &mut rd, &load(&show, 2));
            let j = d.parar();
            assert_eq!(resp.contains(r#""ok":true"#), esperado, "IPC: {r:?} guarda={nome} flag={flag} → {resp}\n{j}");
            casos += 1;
        }
    }
    assert_eq!(casos, 16, "8 resultados × 2 flags");
}

/// Guarda cujo resultado MUDA a cada consulta, pela ordem dada (a última repete-se); devolve o contador de consultas.
fn em_sequencia(resultados: Vec<Result<(), NetworkPolicyError>>) -> (&'static WifiBlockGuard, Arc<std::sync::atomic::AtomicUsize>) {
    let consultas = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let c = Arc::clone(&consultas);
    let g = WifiBlockGuard::com_comandos(
        Arc::new(move || {
            let i = c.fetch_add(1, Ordering::SeqCst);
            resultados[i.min(resultados.len() - 1)].clone().map(|()| "Hardware Port: Ethernet\nDevice: en1\n".into())
        }),
        Arc::new(|_: &str| Some((true, "\tstatus: active\n\ttype: Ethernet\n".into()))),
    );
    (Box::leak(Box::new(g)), consultas)
}

/// **Uma decisão POR `load` (R7.1, N7):** dois `load` no MESMO daemon, com `unload` entre eles,
/// e a guarda a mudar de resultado entre os dois — o 2.º load reflete o 2.º resultado, nas duas
/// ordens. Uma memória «a rede já esteve OK nesta sessão» (ou «já falhou») reprova aqui.
#[test]
fn cada_load_decide_com_o_resultado_da_sua_propria_sonda() {
    let falhou = || Err(NetworkPolicyError::ProbeFailed { probe: "sysfs /sys/class/net", error: "/sys/class/net not found".into() });
    let show = escrever("td029-por-load.lumyx");
    for (nome, primeiro, segundo, arma1, arma2) in [
        ("ok-depois-falha", Ok(()), falhou(), true, false),
        ("falha-depois-ok", falhou(), Ok(()), false, true),
    ] {
        let (guarda, consultas) = em_sequencia(vec![primeiro, segundo]);
        let d = Daemon::subir_com(&format!("por-load-{nome}"), cfg(false, false), None, guarda);
        let (mut s, mut r) = d.cliente();
        pedir(&mut s, &mut r, r#"{"v":1,"id":1,"cmd":"hello","client":"teste"}"#);
        let r1 = pedir(&mut s, &mut r, &load(&show, 2));
        assert_eq!(r1.contains(r#""ok":true"#), arma1, "{nome}: 1.º load → {r1}");
        let u = pedir(&mut s, &mut r, r#"{"v":1,"id":3,"cmd":"unload"}"#);
        // Premissa: o 2.º load só é decidido pelo pré-voo se o 1.º show saiu (sem isto, o 2.º era
        // recusado pela máquina de estados e o teste passava vacuamente — ronda 11, ORC N7).
        assert!(u.contains(r#""ok":true"#), "{nome}: unload → {u}");
        let r2 = pedir(&mut s, &mut r, &load(&show, 4));
        let j = d.parar();
        assert_eq!(consultas.load(Ordering::SeqCst), 2, "{nome}: uma consulta à guarda POR load:\n{j}");
        assert_eq!(r2.contains(r#""ok":true"#), arma2, "{nome}: 2.º load → {r2}\n{j}");
        let ultima = if arma2 { "network_checked" } else { "network_probe_failed" };
        assert_eq!(j.lines().rfind(|l| l.contains("network_")).map(|l| l.contains(ultima)), Some(true),
                   "{nome}: a última linha de rede do journal é a do 2.º load:\n{j}");
    }
}

// ── R8.5: o rig REAL de 5 alvos, pelos dois caminhos de produção ────────────────────────────

/// Uma presença que nunca se consegue sondar → `devices_unverified` (o cenário do NV10).
struct Indisponivel;
impl DevicePresence for Indisponivel {
    fn probe(&self, ip: IpAddr) -> Presence {
        Presence::Unavailable(format!("{ip}: sem rota"))
    }
    fn name(&self) -> &'static str {
        "indisponivel"
    }
}
static INDISPONIVEL: Indisponivel = Indisponivel;
static PRESENTE: Presente = Presente;

/// A guarda com o texto REAL do D3 em Linux (network_guard.rs, `probe_sysfs`); o nome é o da guarda injetada (TD-040).
fn falhada_real() -> &'static WifiBlockGuard {
    estatica(Err(NetworkPolicyError::ProbeFailed { probe: "sysfs /sys/class/net", error: "/sys/class/net not found".into() }))
}

/// 5 nós em TEST-NET-1 (RFC 5737): rede, não loopback, nunca um rig real.
const RIG_E2E: [&str; 5] = ["192.0.2.11", "192.0.2.12", "192.0.2.13", "192.0.2.14", "192.0.2.15"];

/// 6 200 px — o tamanho do rig real (5 robôs): com 1 500 px por nó (ESP32-POE), os 5 nós têm fatia.
fn escrever_rig(nome: &str) -> String {
    let path = std::env::temp_dir().join(format!("{}-{nome}", std::process::id()));
    let mut w = ShowWriter::new(std::fs::File::create(&path).unwrap(), 6_200).unwrap();
    for i in 0..4u64 {
        w.write_frame(&ShowRecord {
            timestamp_ms: i * 25,
            pixels: vec![PixelColor { r: 1, g: 2, b: 3 }; 6_200],
            audio: None,
        })
        .unwrap();
    }
    w.flush().unwrap();
    path.to_str().unwrap().to_string()
}

fn cfg_rig(ov: bool, autoplay: bool) -> Config {
    let mut c = cfg(ov, autoplay);
    c.output = RIG_E2E.iter().map(|s| s.to_string()).collect();
    c
}

/// As linhas de pré-voo do journal, por ordem (só as chaves).
fn chaves_de_pre_voo(j: &str) -> Vec<String> {
    j.lines()
        .filter_map(|l| {
            let i = l.find(r#""notice":""#)? + 10;
            let k = &l[i..i + l[i..].find('"')?];
            (k.starts_with("network_") || k.starts_with("devices_") || k == "preflight_vacuous").then(|| k.to_string())
        })
        .collect()
}

/// **R8.5 (NV1, NV3, NV4, NV10), pelo LAÇO REAL:** o rig de 5 alvos, a guarda com o nome e o
/// texto REAIS do D3, presença que responde ou que não se consegue sondar, override sim/não —
/// no modo CLI (`run_com`) e num `load` por IPC. Em cada um: arma SSE o override foi dado pela
/// CLI; o journal de pré-voo é EXATAMENTE o esperado, linha a linha; e sem a flag NUNCA aparece
/// `network_assumed_by_operator` (um override fabricado no laço — NV10 — reprova aqui).
#[test]
fn o_rig_de_5_alvos_pelo_cli_e_pelo_ipc() {
    let presencas: [(&'static (dyn DevicePresence + Sync), &str); 2] =
        [(&PRESENTE, "devices_checked"), (&INDISPONIVEL, "devices_unverified")];
    for ov in [false, true] {
        for (n, (presenca, chave_dev)) in presencas.iter().enumerate() {
            let rede = if ov { "network_assumed_by_operator" } else { "network_probe_failed" };
            let esperado = vec![rede.to_string(), chave_dev.to_string()];
            // Modo CLI.
            let show = escrever_rig(&format!("td029-rig-{ov}-{n}.lumyx"));
            let d = descriptor_from_path(&show, led_daemon::ShowId(1)).expect("show");
            let mut c = cfg_rig(ov, true);
            c.max_ticks = Some(3);
            let buf = Buf::default();
            let mut jn = Journal::new(buf.clone());
            let mut rt = ShowRuntime::new();
            let mut pacer = SystemPacer::new();
            let parar = AtomicBool::new(false);
            let o = run_com(&mut rt, &show, d, &c, &mut pacer, &mut jn, &parar, falhada_real(), *presenca);
            let j = buf.texto();
            assert_eq!(chaves_de_pre_voo(&j), esperado, "CLI ov={ov} {chave_dev}:\n{j}");
            assert_eq!(o.reason != crate::ExitReason::NeverStarted, ov, "CLI arma sse o override: {o:?}\n{j}");
            if !ov {
                assert_eq!(contar(&j, "network_assumed_by_operator"), 0, "override fabricado (NV10):\n{j}");
            }
            // load por IPC.
            let d = Daemon::subir_com_presenca(&format!("rig-{ov}-{n}"), cfg_rig(ov, false), None, falhada_real(), *presenca);
            let (mut s, mut r) = d.cliente();
            pedir(&mut s, &mut r, r#"{"v":1,"id":1,"cmd":"hello","client":"teste"}"#);
            let resp = pedir(&mut s, &mut r, &load(&show, 2));
            let j = d.parar();
            assert_eq!(chaves_de_pre_voo(&j), esperado, "IPC ov={ov} {chave_dev}:\n{j}");
            assert_eq!(resp.contains(r#""ok":true"#), ov, "IPC arma sse o override: {resp}\n{j}");
            if !ov {
                assert_eq!(contar(&j, "network_assumed_by_operator"), 0, "override fabricado (NV10):\n{j}");
            }
        }
    }
}

