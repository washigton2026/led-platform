//! ADR-0031 — a versão negociada, medida nos **processos** `led-daemon` e `ledctl`, e não na biblioteca: um desvio na
//! cablagem do `main.rs`, ou um cliente que ignore a versão escolhida, não aparece nos testes de `tests/ipc.rs`.

#![cfg(unix)]

use led_daemon_bin::json::{parse, Json};
use led_daemon_bin::proto::SUPORTADAS;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const PRAZO: Duration = Duration::from_secs(10);

fn socket(nome: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("lumyx-m1-{nome}-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&p);
    p
}

struct Processo(Child);
impl Drop for Processo {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// O **binário** oferece exactamente `SUPORTADAS` e vincula a maior, mesmo a um cliente que fala mais.
#[test]
fn o_binario_led_daemon_negoceia_exactamente_suportadas() {
    let sock = socket("daemon");
    let _p = Processo(
        Command::new(env!("CARGO_BIN_EXE_led-daemon"))
            .args(["--socket", sock.to_str().unwrap()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("led-daemon"),
    );
    let fim = Instant::now() + PRAZO;
    let mut s = loop {
        match UnixStream::connect(&sock) {
            Ok(s) => break s,
            Err(e) => assert!(Instant::now() < fim, "o daemon nunca abriu o socket: {e}"),
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    s.set_read_timeout(Some(PRAZO)).unwrap();
    writeln!(s, r#"{{"v":1,"id":1,"cmd":"hello","accepts":[1,2,3,4,5]}}"#).unwrap();
    let mut l = String::new();
    BufReader::new(s).read_line(&mut l).unwrap();
    let j = parse(l.trim()).unwrap();
    let lista = SUPORTADAS.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
    assert_eq!(j.get("accepts"), Some(&parse(&format!("[{lista}]")).unwrap()), "{l}");
    assert_eq!(j.get("protocol").and_then(Json::as_u64), SUPORTADAS.iter().copied().max(), "{l}");
}

/// Um daemon falso de uma ligação: responde ao `hello` com `extra` e devolve a segunda linha recebida, se houver.
fn ledctl_contra(nome: &str, extra: &'static str) -> (Option<i32>, Option<String>) {
    let sock = socket(nome);
    let escuta = UnixListener::bind(&sock).unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut s, _) = escuta.accept().unwrap();
        s.set_read_timeout(Some(PRAZO)).unwrap();
        let mut r = BufReader::new(s.try_clone().unwrap());
        let mut hello = String::new();
        r.read_line(&mut hello).unwrap();
        assert!(hello.contains(r#""cmd":"hello""#), "{hello}");
        writeln!(s, r#"{{"v":1,"id":1,"ok":true{extra}}}"#).unwrap();
        let mut segunda = String::new();
        let n = r.read_line(&mut segunda).expect("nem pedido nem fecho dentro do prazo");
        if n > 0 {
            let _ = writeln!(s, r#"{{"v":1,"id":2,"ok":true,"pong":true}}"#);
        }
        tx.send((n > 0).then(|| segunda.trim().to_string())).unwrap();
    });
    let o = Command::new(env!("CARGO_BIN_EXE_ledctl"))
        .args(["--socket", sock.to_str().unwrap(), "ping"])
        .output()
        .expect("ledctl");
    (o.status.code(), rx.recv_timeout(PRAZO * 2).expect("o daemon falso não acabou"))
}

/// O `ledctl` não segue em frente numa versão que não fala nem numa que não percebe: sai com 1 e **não envia** o comando.
#[test]
fn o_ledctl_recusa_uma_versao_que_nao_fala() {
    for (nome, extra) in [("ctl-v99", r#","protocol":99"#), ("ctl-lixo", r#","protocol":"1""#)] {
        assert_eq!(ledctl_contra(nome, extra), (Some(1), None), "{extra}");
    }
}

/// Controlo: a versão que fala, ou um daemon anterior ao M1 (sem `protocol`), e o comando sai em `v:1`.
#[test]
fn o_ledctl_segue_na_versao_vinculada() {
    for (nome, extra) in [("ctl-v1", r#","protocol":1"#), ("ctl-antigo", "")] {
        let (saida, linha) = ledctl_contra(nome, extra);
        let j = parse(&linha.expect("o comando tinha de sair")).unwrap();
        assert_eq!(saida, Some(0), "{extra}");
        assert_eq!(j.get("v").and_then(Json::as_u64), Some(1), "{extra}");
        assert_eq!(j.get("cmd").and_then(Json::as_str), Some("ping"), "{extra}");
    }
}
