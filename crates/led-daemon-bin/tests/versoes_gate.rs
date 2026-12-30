//! ADR-0031 / D-M1-1 — o gate de TEXTO das versões do IPC. Sem `cfg(unix)`: lê o fonte, por isso corre também no
//! Windows, onde o `tests/ipc.rs` não corre.
//!
//! O texto só apanha formas conhecidas. O efeito é medido com processos reais em `versoes_processos.rs` e, do lado do
//! console, em `led-console-bin/tests/negociacao.rs`.

use led_daemon_bin::proto::SUPORTADAS;
use std::path::{Path, PathBuf};

fn fontes(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("src/") {
        let p = e.expect("entrada").path();
        if p.is_dir() {
            fontes(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// O código de produção de um fonte: sem linhas de comentário, sem o `mod tests` final, sem espaços e sem `\` — assim
/// `"v":`, `\"v\" :` e a forma partida em linhas ficam iguais.
fn normalizado(texto: &str) -> String {
    let texto = texto.replace("\r\n", "\n");
    let producao = texto.split("#[cfg(test)]\nmod tests").next().unwrap_or_default();
    producao
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .flat_map(str::chars)
        .filter(|c| !c.is_whitespace() && *c != '\\')
        .collect()
}

/// (caminho, código normalizado) de todo o `src/` do daemon e do console.
fn producao() -> Vec<(String, String)> {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut ficheiros = Vec::new();
    fontes(&raiz.join("src"), &mut ficheiros);
    fontes(&raiz.join("../led-console-bin/src"), &mut ficheiros);
    ficheiros
        .iter()
        .map(|p| {
            let nome = p.to_string_lossy().replace('\\', "/");
            (nome, normalizado(&std::fs::read_to_string(p).expect("fonte")))
        })
        .collect()
}

/// `com_versoes` existe para os testes. Em todo o `src/` dos dois crates só pode aparecer a sua definição.
#[test]
fn a_producao_nunca_injecta_versoes() {
    let com: Vec<_> = producao()
        .into_iter()
        .flat_map(|(nome, t)| vec![nome; t.matches("com_versoes").count()])
        .collect();
    assert_eq!(com.len(), 1, "só a definição de `com_versoes` pode existir em src/: {com:?}");
    assert!(com[0].ends_with("led-daemon-bin/src/server.rs"), "{com:?}");
}

/// O envelope constrói-se em `proto.rs`, e só lá — com ou sem aspas escapadas.
#[test]
fn so_o_proto_escreve_o_envelope() {
    let com: Vec<_> =
        producao().into_iter().filter(|(_, t)| t.contains(r#""v":"#)).map(|(nome, _)| nome).collect();
    assert_eq!(com.len(), 1, "usa proto::{{ok_line, err_line, event_line, pedido_line}}: {com:?}");
    assert!(com[0].ends_with("led-daemon-bin/src/proto.rs"), "{com:?}");
}

/// O normalizador vê as formas que o gate anterior deixava passar, e não vê comentários nem testes.
#[test]
fn o_normalizador_ve_as_formas_escapadas() {
    for mau in [r#"r"{"v":1}""#, r#""{\"v\":1}""#, "\"{\\\"v\\\"\n  : 1}\""] {
        assert!(normalizado(mau).contains(r#""v":"#), "{mau}");
    }
    for bom in ["  // {\"v\":1}", "fn f() {}\r\n#[cfg(test)]\r\nmod tests { \"v\": }"] {
        assert!(!normalizado(bom).contains(r#""v":"#), "{bom}");
    }
}

/// **D-M1-1** — a v2 entra com o primeiro comando que a exija. Quem a acrescentar no D6 muda esta linha **no mesmo
/// commit** do comando; sem comando, uma v2 vazia não chega a produção.
#[test]
fn a_v2_so_entra_com_o_primeiro_comando_do_d6() {
    assert_eq!(SUPORTADAS, &[1], "v2 sem comando v2? Ver ADR-0031, Emenda 1, ponto 1");
}
