//! ADR-0031 — o console usa a versão que o daemon vinculou, e recusa uma que não fala. Medido contra um daemon falso:
//! o verdadeiro só fala a v1, e com uma só versão ignorar o `protocol` não se distingue de o ler.

#![cfg(unix)]

use led_console_bin::ipc::{Erro, Ligacao};
use led_daemon_bin::json::{parse, Json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::sync::mpsc;
use std::time::Duration;

const PRAZO: Duration = Duration::from_secs(10);

/// Abre uma ligação e faz um `ping`, contra um daemon que responde ao `hello` com `extra`. Devolve o desfecho do
/// cliente e a segunda linha que o daemon recebeu.
fn console_contra(nome: &str, extra: &'static str) -> (Result<String, Erro>, Option<String>) {
    let sock = std::env::temp_dir().join(format!("lumyx-m1-con-{nome}-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&sock);
    let escuta = UnixListener::bind(&sock).unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut s, _) = escuta.accept().unwrap();
        s.set_read_timeout(Some(PRAZO)).unwrap();
        let mut r = BufReader::new(s.try_clone().unwrap());
        r.read_line(&mut String::new()).unwrap();
        writeln!(s, r#"{{"v":1,"id":1,"ok":true{extra}}}"#).unwrap();
        let mut segunda = String::new();
        let n = r.read_line(&mut segunda).expect("nem pedido nem fecho dentro do prazo");
        if n > 0 {
            let _ = writeln!(s, r#"{{"v":1,"id":2,"ok":true,"pong":true}}"#);
        }
        tx.send((n > 0).then(|| segunda.trim().to_string())).unwrap();
    });
    // A ligação cai no fim da expressão: o daemon falso vê o fecho mesmo quando nada mais é enviado.
    let desfecho = Ligacao::abrir(sock.to_str().unwrap(), "teste").and_then(|mut l| l.pedir("ping", ""));
    (desfecho, rx.recv_timeout(PRAZO * 2).expect("o daemon falso não acabou"))
}

#[test]
fn o_console_recusa_uma_versao_que_nao_fala_sem_enviar_mais_nada() {
    for (nome, extra) in [("v99", r#","protocol":99"#), ("lixo", r#","protocol":"1""#)] {
        let (desfecho, segunda) = console_contra(nome, extra);
        let e = desfecho.expect_err(extra);
        assert_eq!((e.http_status(), e.code()), (502, "console.bad_response"), "{extra}: {e:?}");
        assert_eq!(segunda, None, "{extra}: seguiu em frente");
    }
}

/// Controlo: a versão que fala, ou um daemon anterior ao M1 (sem `protocol`).
#[test]
fn o_console_segue_na_versao_vinculada() {
    for (nome, extra) in [("v1", r#","protocol":1"#), ("antigo", "")] {
        let (desfecho, segunda) = console_contra(nome, extra);
        assert!(desfecho.is_ok(), "{extra}: {desfecho:?}");
        let j = parse(&segunda.expect("o comando tinha de sair")).unwrap();
        assert_eq!(j.get("v").and_then(Json::as_u64), Some(1), "{extra}");
        assert_eq!(j.get("cmd").and_then(Json::as_str), Some("ping"), "{extra}");
    }
}
