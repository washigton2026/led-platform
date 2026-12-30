//! Testes de integração do IPC (GS3) — os seis cenários do enunciado.
//!
//! Sobem um `ControlPlane` + `Server` reais em socket temporário e falam o protocolo por
//! bytes. Não há mock do transporte: se o enquadramento por linha estiver errado, falha aqui.

#![cfg(unix)]

use led_daemon_bin::json::parse;
use led_daemon_bin::server::{ControlPlane, Server};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

struct Fixture {
    path: std::path::PathBuf,
    cp: Arc<ControlPlane>,
    flag: Arc<AtomicBool>,
}

/// O servidor **de produção**: o conjunto de versões é o que `Server::bind` escolheu. Não passar por `com_versoes`:
/// substituiria esse conjunto, e um `bind` errado ficava verde.
fn subir(nome: &str) -> Fixture {
    arrancar(nome, |s| s)
}

/// Com um conjunto de versões **injectado**: é o que torna o invariante 4 do ADR-0031 mensurável.
fn subir_com(nome: &str, versoes: &'static [u64]) -> Fixture {
    arrancar(nome, |s| s.com_versoes(versoes))
}

fn arrancar(nome: &str, preparar: impl FnOnce(Server) -> Server) -> Fixture {
    let path = std::env::temp_dir().join(format!("lumyx-gs3-{nome}-{}.sock", std::process::id()));
    let flag = Arc::new(AtomicBool::new(false));
    let cp = ControlPlane::new(Arc::clone(&flag));
    let srv = preparar(Server::bind(&path).expect("bind"));
    srv.spawn(Arc::clone(&cp));
    Fixture { path, cp, flag }
}

struct Cliente {
    s: UnixStream,
    r: BufReader<UnixStream>,
}

impl Cliente {
    fn ligar(f: &Fixture) -> std::io::Result<Self> {
        let s = UnixStream::connect(&f.path)?;
        let r = BufReader::new(s.try_clone()?);
        Ok(Self { s, r })
    }
    fn envia(&mut self, l: &str) -> String {
        writeln!(self.s, "{l}").unwrap();
        self.s.flush().unwrap();
        self.le()
    }
    fn le(&mut self) -> String {
        let mut l = String::new();
        self.r.read_line(&mut l).unwrap();
        l.trim().to_string()
    }
    fn hello(&mut self) -> String {
        self.envia(r#"{"v":1,"id":1,"cmd":"hello","client":"teste"}"#)
    }
}

/// Extrai o token do detalhe `repita com "confirm":"cfm-…"`.
///
/// Escrito como função e não inline porque a 1.ª versão usava `split('"').nth(1)`, que
/// devolve `confirm` — o rótulo, não o valor. Um teste de duas fases que usa o token errado
/// testa a rejeição, não a aceitação.
fn token_de(resposta: &str) -> String {
    let detalhe = parse(resposta)
        .unwrap()
        .get("error")
        .and_then(|e| e.get("detail").cloned())
        .and_then(|d| d.as_str().map(String::from))
        .expect("detalhe com o token");
    let marca = "\"confirm\":\"";
    let i = detalhe.find(marca).expect("marca do token") + marca.len();
    detalhe[i..].split('"').next().expect("token").to_string()
}

fn campo(l: &str, k: &str) -> String {
    parse(l).unwrap().get(k).map(|v| v.to_string()).unwrap_or_default()
}
fn erro_code(l: &str) -> String {
    parse(l)
        .unwrap()
        .get("error")
        .and_then(|e| e.get("code").cloned())
        .and_then(|c| c.as_str().map(String::from))
        .unwrap_or_default()
}

fn erro_detalhe(l: &str) -> String {
    parse(l)
        .unwrap()
        .get("error")
        .and_then(|e| e.get("detail").cloned())
        .and_then(|c| c.as_str().map(String::from))
        .unwrap_or_default()
}

// ── 1. Conexão ────────────────────────────────────────────────────────────────
#[test]
fn conexao_e_handshake() {
    let f = subir("conn");
    let mut c = Cliente::ligar(&f).unwrap();
    let r = c.hello();
    assert_eq!(campo(&r, "ok"), "true", "{r}");
    assert_eq!(campo(&r, "id"), "1", "a resposta correlaciona pelo id");
    assert_eq!(campo(&r, "v"), "1");
    let p = c.envia(r#"{"v":1,"id":2,"cmd":"ping"}"#);
    assert_eq!(campo(&p, "pong"), "true", "{p}");
}

/// O socket é **owner-only**. Isto é `/security`, não estética.
#[test]
fn socket_e_owner_only_0600() {
    use std::os::unix::fs::PermissionsExt;
    let f = subir("perm");
    let m = std::fs::metadata(&f.path).unwrap().permissions().mode() & 0o777;
    assert_eq!(m, 0o600, "socket tem de ser 0600, veio {m:o}");
}

/// Nada é aceite antes do `hello`.
#[test]
fn comando_antes_do_hello_e_recusado() {
    let f = subir("auth");
    let mut c = Cliente::ligar(&f).unwrap();
    let r = c.envia(r#"{"v":1,"id":9,"cmd":"status"}"#);
    assert_eq!(erro_code(&r), "unauthenticated", "{r}");
    assert_eq!(campo(&r, "id"), "9", "mesmo a recusar, o id volta");
}

// ── 2. Reconexão ──────────────────────────────────────────────────────────────
#[test]
fn reconexao_apos_desligar() {
    let f = subir("recon");
    {
        let mut c = Cliente::ligar(&f).unwrap();
        assert_eq!(campo(&c.hello(), "ok"), "true");
    } // cai fora de escopo: socket fechado
    let mut c2 = Cliente::ligar(&f).expect("o servidor tem de continuar a aceitar");
    assert_eq!(campo(&c2.hello(), "ok"), "true", "reconexão tem de funcionar");
}

// ── 3. Múltiplos clientes ─────────────────────────────────────────────────────
#[test]
fn multiplos_clientes_em_simultaneo() {
    let f = subir("multi");
    let mut a = Cliente::ligar(&f).unwrap();
    let mut b = Cliente::ligar(&f).unwrap();
    let mut c = Cliente::ligar(&f).unwrap();
    assert_eq!(campo(&a.hello(), "ok"), "true");
    assert_eq!(campo(&b.hello(), "ok"), "true");
    assert_eq!(campo(&c.hello(), "ok"), "true");
    // Cada ligação tem o SEU handshake: o `hello` de um não autentica o outro.
    assert_eq!(campo(&a.envia(r#"{"v":1,"id":5,"cmd":"ping"}"#), "pong"), "true");
    assert_eq!(campo(&b.envia(r#"{"v":1,"id":6,"cmd":"version"}"#), "protocol"), "1");
    assert_eq!(campo(&c.envia(r#"{"v":1,"id":7,"cmd":"status"}"#), "ok"), "true");
}

#[test]
fn subscribe_recebe_eventos_e_so_quem_pediu() {
    let f = subir("sub");
    let mut a = Cliente::ligar(&f).unwrap();
    a.hello();
    assert_eq!(campo(&a.envia(r#"{"v":1,"id":2,"cmd":"subscribe"}"#), "subscribed"), "true");
    assert_eq!(f.cp.subscribers(), 1, "um subscritor registado");

    f.cp.broadcast(r#"{"event":"teste"}"#);
    let ev = a.le();
    assert_eq!(campo(&ev, "async"), "true", "evento assíncrono: {ev}");
    assert!(ev.contains(r#""event":"teste""#), "{ev}");
    assert!(parse(&ev).unwrap().get("id").is_none(), "evento NÃO tem id — não responde a nada");
}

/// Um subscritor que desliga é **podado** — sem isto o `Sender` acumula para sempre.
#[test]
fn subscritor_morto_e_podado() {
    let f = subir("prune");
    {
        let mut a = Cliente::ligar(&f).unwrap();
        a.hello();
        a.envia(r#"{"v":1,"id":2,"cmd":"subscribe"}"#);
        assert_eq!(f.cp.subscribers(), 1);
    }
    // **Barreira causal, não `yield_now()`.**
    //
    // A poda só acontece quando o `send` falha, e ele só falha depois de a thread escritora
    // do subscritor notar o socket fechado e sair (largando o `Receiver`). Isso é assíncrono:
    // `yield_now()` não é sincronização, é uma sugestão ao escalonador. Com ele, este teste
    // reprovava em cerca de 3 de 5 execuções — flake **anterior** a esta fatia, encontrado ao
    // correr a suíte repetidamente. É a mesma classe do TD-003, e a correção é a mesma:
    // esperar pela **condição observável**, com prazo.
    let limite = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while f.cp.subscribers() != 0 && std::time::Instant::now() < limite {
        f.cp.broadcast(r#"{"event":"x"}"#);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(f.cp.subscribers(), 0, "ligação morta tem de ser removida");
}

// ── 4. Socket inexistente ─────────────────────────────────────────────────────
#[test]
fn socket_inexistente_falha_sem_panico() {
    let e = UnixStream::connect("/tmp/lumyx-nao-existe-de-todo.sock");
    assert!(e.is_err(), "ligar a um socket que não existe tem de dar erro");
}

/// Socket órfão de uma execução anterior **não** impede o arranque.
#[test]
fn socket_orfao_e_substituido() {
    let path = std::env::temp_dir().join(format!("lumyx-gs3-orfao-{}.sock", std::process::id()));
    std::fs::write(&path, b"lixo de uma execucao anterior").unwrap();
    let srv = Server::bind(&path).expect("socket órfão não pode bloquear o arranque");
    assert_eq!(srv.path(), path);
}

// ── 5. Comando inválido ───────────────────────────────────────────────────────
#[test]
fn comandos_invalidos_tem_codigo_proprio_e_preservam_o_id() {
    let f = subir("inval");
    let mut c = Cliente::ligar(&f).unwrap();
    c.hello();
    for (pedido, esperado) in [
        (r#"{"v":1,"id":10,"cmd":"autodestruir"}"#, "unknown_command"),
        (r#"{"v":99,"id":11,"cmd":"ping"}"#, "unsupported_version"),
        (r#"{"v":1,"id":12,"cmd":"seek"}"#, "invalid_args"),
        (r#"nao e json"#, "bad_request"),
    ] {
        let r = c.envia(pedido);
        assert_eq!(erro_code(&r), esperado, "{pedido} → {r}");
    }
    // A ligação SOBREVIVE a quatro pedidos inválidos seguidos.
    assert_eq!(campo(&c.envia(r#"{"v":1,"id":13,"cmd":"ping"}"#), "pong"), "true");
}

/// Um `load` de ficheiro inexistente é recusado com código próprio — e o daemon continua.
#[test]
fn load_de_ficheiro_inexistente_nao_derruba_o_daemon() {
    let f = subir("loaderr");
    let mut c = Cliente::ligar(&f).unwrap();
    c.hello();
    // Sem laço a drenar a fila, o pedido expira em `engine_busy` — que também é um código
    // enumerado e também prova que a ligação não morre.
    let r = c.envia(r#"{"v":1,"id":3,"cmd":"load","args":{"path":"/nao/existe.lumyx"}}"#);
    let code = erro_code(&r);
    assert!(
        code == "load_failed" || code == "engine_busy",
        "esperava um código enumerado, veio {r}"
    );
    assert_eq!(campo(&c.envia(r#"{"v":1,"id":4,"cmd":"ping"}"#), "pong"), "true");
}

// ── 6. Shutdown remoto ────────────────────────────────────────────────────────

/// **Duas fases.** Sem `confirm` nada acontece — só um token.
#[test]
fn shutdown_exige_confirmacao_em_duas_fases() {
    let f = subir("shut");
    let mut c = Cliente::ligar(&f).unwrap();
    c.hello();

    let r1 = c.envia(r#"{"v":1,"id":2,"cmd":"shutdown"}"#);
    assert_eq!(erro_code(&r1), "confirmation_required", "{r1}");
    assert!(!f.flag.load(Ordering::Relaxed), "a 1.ª fase NAO pode encerrar nada");

    let token = token_de(&r1);

    let r2 = c.envia(&format!(r#"{{"v":1,"id":3,"cmd":"shutdown","confirm":"{token}"}}"#));
    assert_eq!(campo(&r2, "shutting_down"), "true", "{r2}");
    assert!(f.flag.load(Ordering::Relaxed), "a 2.ª fase encerra");
}

#[test]
fn token_de_confirmacao_e_de_uso_unico() {
    let f = subir("tok");
    let mut c = Cliente::ligar(&f).unwrap();
    c.hello();
    let r1 = c.envia(r#"{"v":1,"id":2,"cmd":"shutdown"}"#);
    let token = token_de(&r1);

    assert_eq!(campo(&c.envia(&format!(r#"{{"v":1,"id":3,"cmd":"shutdown","confirm":"{token}"}}"#)), "shutting_down"), "true");
    let r3 = c.envia(&format!(r#"{{"v":1,"id":4,"cmd":"shutdown","confirm":"{token}"}}"#));
    assert_eq!(erro_code(&r3), "confirmation_required", "token reutilizado tem de falhar: {r3}");
}

#[test]
fn token_errado_e_recusado() {
    let f = subir("badtok");
    let mut c = Cliente::ligar(&f).unwrap();
    c.hello();
    c.envia(r#"{"v":1,"id":2,"cmd":"shutdown"}"#);
    let r = c.envia(r#"{"v":1,"id":3,"cmd":"shutdown","confirm":"cfm-inventado"}"#);
    assert_eq!(erro_code(&r), "confirmation_required", "{r}");
    assert!(!f.flag.load(Ordering::Relaxed), "token errado não encerra");
}

/// A fronteira dos 64 KiB é uma **linha**, não uma zona — e é o `+1` do `take(MAX_LINE + 1)`
/// que a mantém no sítio certo.
///
/// Um teto imposto durante a leitura tem uma forma fácil de errar: cortar um byte cedo e
/// recusar um pedido legítimo de exatamente 64 KiB. Este teste anda um passo para cada lado.
/// Sem ele, `take(MAX_LINE)` passaria em tudo o resto e partiria o caso da fronteira.
#[test]
fn um_passo_de_cada_lado_do_teto_muda_o_veredito() {
    use led_daemon_bin::server::MAX_LINE;

    // Um `hello` válido, enchido no campo `client` até dar exatamente MAX_LINE bytes.
    let molde = |enchimento: usize| {
        format!(r#"{{"v":1,"id":1,"cmd":"hello","client":"{}"}}"#, "A".repeat(enchimento))
    };
    let base = molde(0).len();
    let no_teto = molde(MAX_LINE - base);
    assert_eq!(no_teto.len(), MAX_LINE, "o molde tem de assentar no teto exato");

    let f = subir("teto");
    let mut c = Cliente::ligar(&f).unwrap();
    let r = c.envia(&no_teto);
    assert_eq!(
        campo(&r, "client").len(),
        MAX_LINE - base + 2, // +2 pelas aspas do JSON
        "uma linha de exatamente {MAX_LINE} bytes é legítima e tem de ser aceite: {}",
        &r[..r.len().min(120)]
    );

    // Um byte acima: recusado — e a ligação fecha, por isso a escrita pode partir a meio.
    // Um `writeln!().unwrap()` aqui rebentaria com `BrokenPipe` e o teste culparia o cliente
    // por aquilo que o daemon fez de propósito.
    let acima = molde(MAX_LINE - base + 1);
    assert_eq!(acima.len(), MAX_LINE + 1);
    let mut c2 = Cliente::ligar(&f).unwrap();
    let _ = c2.s.write_all(acima.as_bytes());
    let _ = c2.s.write_all(b"\n");
    let _ = c2.s.flush();
    let r2 = c2.le();
    assert_eq!(erro_code(&r2), "bad_request", "um byte acima do teto tem de ser recusado: {r2}");

    // O **código** não chega para distinguir: JSON malformado também é `bad_request`. Se o
    // teto fosse `take(MAX_LINE)` sem o `+1`, a linha seria **truncada** e o daemon
    // responderia `bad_request` por JSON inválido — mesma resposta, motivo errado, e o resto
    // da linha ficaria no socket a ser lido como um pedido novo. Estas duas asserções são o
    // que separa "recusei porque é longa" de "engasguei-me com um fragmento".
    assert!(
        erro_detalhe(&r2).contains("demasiado longa"),
        "a recusa tem de ser por comprimento, não por JSON truncado: {r2}"
    );
    let mut sobra = String::new();
    let n = c2.r.read_line(&mut sobra).unwrap_or(0);
    assert_eq!(n, 0, "a ligação devia ter fechado; o resto da linha voltou como pedido: {sobra}");
}

// ── ADR-0031, fatia 1-A: `accepts` derivado da fonte única ───────────────────
//
// Com uma só versão, «versão da ligação» e «versão do daemon» são indistinguíveis (ADR-0029 §8).
// O invariante 4 mede-se mais abaixo, com um conjunto injectado.

/// **I1** — o `hello` em `v:1` continua a ser aceite. É o chão da decisão 1 do ADR-0031, e o
/// chão não é negociável: nenhuma mudança em `SUPORTADAS` o pode derrubar.
#[test]
fn o_hello_em_v1_continua_a_ser_aceite() {
    let f = subir("adr0031-i1");
    let mut c = Cliente::ligar(&f).expect("ligar");
    let r = c.hello();
    assert!(r.contains(r#""ok":true"#), "o hello em v:1 tem de ser aceite; linha: {r}");
}

/// **I2** — `accepts` **ausente** no pedido continua a ser lido como `[1]` (decisão 2).
///
/// Um cliente v1 literal, que nunca ouviu falar do campo, não pode passar a ser recusado por
/// esta fatia. Duas asserções, porque a primeira sozinha não chega: além de o `hello` ser
/// aceite, a ligação tem de ficar mesmo **estabelecida** — se o handshake fosse aceite mas
/// não marcasse `hello_done`, o comando seguinte levaria `unauthenticated` e o campo ausente
/// teria partido a ligação num sítio diferente daquele onde se olha.
#[test]
fn accepts_ausente_no_pedido_continua_a_ser_lido_como_v1() {
    let f = subir("adr0031-i2");
    let mut c = Cliente::ligar(&f).expect("ligar");

    let r = c.envia(r#"{"v":1,"id":1,"cmd":"hello","client":"cliente-v1-literal"}"#);
    assert!(
        r.contains(r#""ok":true"#),
        "um cliente sem o campo `accepts` tem de continuar a ser aceite; linha: {r}"
    );

    let p = c.envia(r#"{"v":1,"id":2,"cmd":"ping"}"#);
    assert!(
        p.contains(r#""pong":true"#),
        "a ligação tinha de ficar estabelecida pelo hello sem `accepts`; linha: {p}"
    );
}

/// **I3** — o `accepts` da resposta é **derivado** de `proto::SUPORTADAS`, nunca um literal.
///
/// O esperado é construído **aqui**, a partir da fonte única, e deliberadamente **não** por
/// chamada a `accepts_json()` — isso compararia a função consigo própria e passaria com
/// qualquer valor. Assim:
///
/// - um literal plantado no `server.rs` (`"[1,2]"`) faz o observado divergir do derivado → reprova;
/// - acrescentar uma versão a `SUPORTADAS` move **os dois lados juntos** → continua verde, que
///   é exactamente a propriedade que o ADR-0031 decisão 2 exige («não pode divergir dele»).
#[test]
fn o_accepts_do_hello_e_derivado_da_fonte_unica() {
    // Sem esta guarda o teste seria vacuoso com `SUPORTADAS` vazio: o esperado seria `[]` e
    // qualquer coisa que também fosse `[]` passaria. Zero extracções é FALHA, nunca "nada a
    // verificar" (KB-012).
    assert!(
        !led_daemon_bin::proto::SUPORTADAS.is_empty(),
        "SUPORTADAS vazio tornaria este teste vacuoso"
    );

    let esperado = format!(
        "[{}]",
        led_daemon_bin::proto::SUPORTADAS
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(",")
    );

    let f = subir("adr0031-i3");
    let mut c = Cliente::ligar(&f).expect("ligar");
    let r = c.hello();

    assert!(
        r.contains(&format!(r#""accepts":{esperado}"#)),
        "o `accepts` do hello tem de ser {esperado}, derivado de SUPORTADAS; linha: {r}"
    );
}

// ── ADR-0031, M1: negociação por ligação ─────────────────────────────────────

const BILINGUE: &[u64] = &[1, 2];

fn hello_com(c: &mut Cliente, accepts: &str) -> String {
    c.envia(&format!(r#"{{"v":1,"id":1,"cmd":"hello","client":"t","accepts":{accepts}}}"#))
}

/// **I4** — a resposta **e os eventos** saem na versão da ligação, não na do daemon. Duas
/// ligações simultâneas, dialectos diferentes, o mesmo evento.
#[test]
fn duas_ligacoes_falam_dialectos_diferentes_em_respostas_e_eventos() {
    let f = subir_com("m1-i4", BILINGUE);
    let mut ligacoes = Vec::new();
    for (accepts, n) in [("[1]", "1"), ("[1,2]", "2")] {
        let mut c = Cliente::ligar(&f).unwrap();
        let h = hello_com(&mut c, accepts);
        assert_eq!(campo(&h, "v"), "1", "a resposta ao hello viaja no chão: {h}");
        assert_eq!(campo(&h, "protocol"), n, "{h}");
        assert_eq!(campo(&h, "accepts"), parse("[1,2]").unwrap().to_string(), "{h}");
        ligacoes.push((c, n));
    }
    for (c, n) in &mut ligacoes {
        let r = c.envia(&format!(r#"{{"v":{n},"id":2,"cmd":"version"}}"#));
        assert_eq!((campo(&r, "v"), campo(&r, "protocol")), (n.to_string(), n.to_string()), "{r}");
        // Uma recusa também sai no dialecto da ligação.
        let r = c.envia(&format!(r#"{{"v":{n},"id":3,"cmd":"nao_existe"}}"#));
        assert_eq!((campo(&r, "v"), erro_code(&r)), (n.to_string(), "unknown_command".into()), "{r}");
        let r = c.envia(&format!(r#"{{"v":{n},"id":4,"cmd":"subscribe"}}"#));
        assert_eq!(campo(&r, "ok"), "true", "{r}");
    }
    f.cp.broadcast(r#"{"event":"m1"}"#);
    for (c, n) in &mut ligacoes {
        let e = c.le();
        assert!(e.contains(r#""event":"m1""#), "{e}");
        assert_eq!(campo(&e, "v"), *n, "o evento sai no dialecto do subscritor: {e}");
    }
}

/// **I5** — sem intersecção: recusa em `v:1` que nomeia os dois conjuntos, a ligação continua
/// viva **e por negociar**: um novo `hello` ainda a pode vincular.
#[test]
fn sem_interseccao_a_ligacao_continua_viva_e_por_negociar() {
    let f = subir_com("m1-i5", BILINGUE);
    let mut c = Cliente::ligar(&f).unwrap();
    let r = hello_com(&mut c, "[3,4]");
    assert_eq!((campo(&r, "v"), erro_code(&r)), ("1".into(), "unsupported_version".into()), "{r}");
    let d = erro_detalhe(&r);
    assert!(d.contains("[3,4]") && d.contains("[1,2]"), "{d}");

    let r = c.envia(r#"{"v":1,"id":2,"cmd":"ping"}"#);
    assert_eq!(erro_code(&r), "unauthenticated", "um hello recusado não autentica: {r}");
    let r = hello_com(&mut c, "[2]");
    assert_eq!(campo(&r, "protocol"), "2", "{r}");
}

/// **D-M1-3** — um segundo `hello` não renegoceia, e a ligação continua na versão que tinha.
/// **D-M1-2** — uma linha noutra versão, mesmo suportada, é recusada no dialecto da ligação.
#[test]
fn depois_do_vinculo_o_dialecto_nao_muda() {
    let f = subir_com("m1-revinculo", BILINGUE);
    let mut c = Cliente::ligar(&f).unwrap();
    hello_com(&mut c, "[1,2]");

    let r = c.envia(r#"{"v":2,"id":7,"cmd":"hello","accepts":[1]}"#);
    assert_eq!((campo(&r, "v"), erro_code(&r)), ("2".into(), "bad_request".into()), "{r}");
    let r = c.envia(r#"{"v":1,"id":8,"cmd":"ping"}"#);
    assert_eq!((campo(&r, "v"), erro_code(&r)), ("2".into(), "unsupported_version".into()), "{r}");
    let r = c.envia(r#"{"v":2,"id":9,"cmd":"version"}"#);
    assert_eq!(campo(&r, "protocol"), "2", "a ligação tinha de sobreviver em v:2: {r}");
}

/// **Decisão 6** — antes do vínculo tudo sai em `v:1`, seja qual for a versão pedida.
#[test]
fn antes_do_vinculo_responde_se_em_v1() {
    let f = subir_com("m1-chao", BILINGUE);
    let mut c = Cliente::ligar(&f).unwrap();
    for (linha, codigo) in [
        (r#"{"v":2,"id":1,"cmd":"hello"}"#, "unsupported_version"),
        (r#"{"v":1,"id":1,"cmd":"ping"}"#, "unauthenticated"),
        (r#"{"v":1,"id":1,"cmd":"hello","accepts":"x"}"#, "bad_request"),
        ("lixo", "bad_request"),
    ] {
        let r = c.envia(linha);
        assert_eq!((campo(&r, "v"), erro_code(&r)), ("1".into(), codigo.into()), "{linha} → {r}");
    }
}

/// **D-M1-3** no servidor de produção: em v1, o único caso alcançável hoje, o segundo `hello` também é recusado e a
/// ligação continua viva.
#[test]
fn em_producao_um_segundo_hello_e_recusado() {
    let f = subir("m1-hello-2x");
    let mut c = Cliente::ligar(&f).unwrap();
    assert_eq!(campo(&c.hello(), "ok"), "true");
    let r = c.hello();
    assert_eq!((campo(&r, "v"), erro_code(&r)), ("1".into(), "bad_request".into()), "{r}");
    let r = c.envia(r#"{"v":1,"id":3,"cmd":"ping"}"#);
    assert_eq!(campo(&r, "pong"), "true", "a ligação tinha de sobreviver: {r}");
}

/// A recusa por linha longa também sai no dialecto da ligação (o ramo não passa por `Request::analisar`).
#[test]
fn a_linha_longa_e_recusada_no_dialecto_da_ligacao() {
    let f = subir_com("m1-longa", BILINGUE);
    let mut c = Cliente::ligar(&f).unwrap();
    hello_com(&mut c, "[1,2]");
    // Exactamente um byte acima do teto e sem `\n`: o servidor lê tudo antes de fechar, e o fecho não apaga a resposta.
    c.s.write_all(&vec![b'x'; led_daemon_bin::limits::MAX_LINE + 1]).unwrap();
    let r = c.le();
    assert_eq!((campo(&r, "v"), erro_code(&r)), ("2".into(), "bad_request".into()), "{r}");
    assert!(erro_detalhe(&r).contains("demasiado longa"), "{r}");
}
