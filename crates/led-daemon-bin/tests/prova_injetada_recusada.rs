//! TD-040 adenda 4 (P-a) — o teste negativo do CIO: um artefacto de PRODUÇÃO tenta abrir uma saída com uma prova de
//! sonda injetada. Um teste de integração compila a lib do led-daemon-bin SEM `cfg(test)` — a mesma configuração de um
//! binário de produção, em debug ou release, com quaisquer features. Nesse artefacto a prova emitida por uma sonda
//! injetada tem de ser recusada no ponto de efeito, antes de qualquer socket, mesmo que COBRA o alvo e mesmo que venha do
//! override. Nada é enviado: o alvo de rede é TEST-NET-2 (RFC 5737) e a recusa vem antes do bind.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::net::SocketAddr;
use std::sync::Arc;

use led_daemon_bin::{profile_by_name, OutputConfig, OutputManager};
use led_hal::{AssumeNoWifi, Origem, SaidaAutorizada, WifiBlockGuard};

fn cfg_ddp(alvo: SocketAddr) -> OutputConfig {
    let perfil = profile_by_name("esp32-poe-wled-ddp").expect("preset DDP do catálogo");
    OutputConfig::resolve(&perfil, &alvo.to_string(), 8).expect("cfg")
}

fn recusada(prova: &SaidaAutorizada, alvo: SocketAddr, caso: &str) {
    assert!(prova.cobre(&alvo), "{caso}: premissa — a prova cobre o alvo, só a proveniência pode recusar");
    match OutputManager::open(cfg_ddp(alvo), prova) {
        Ok(_) => panic!("{caso}: um artefacto de produção abriu a saída com uma prova de sonda injetada"),
        Err(e) => {
            assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "{caso}: {e}");
            assert!(e.to_string().contains("sonda injetada"), "{caso}: {e}");
        }
    }
}

#[test]
fn um_artefacto_de_producao_recusa_a_prova_de_sonda_injetada() {
    let alvo: SocketAddr = "198.51.100.10:4048".parse().unwrap();
    // 1. a sonda injetada mede «sem WiFi» e emite uma prova Verificada
    let g = WifiBlockGuard::com_comandos(Arc::new(|| Ok("Hardware Port: Ethernet\nDevice: en1\n".into())), Arc::new(|_: &str| Some((true, "\tstatus: active\n\ttype: Ethernet\n".into()))));
    let p = g.autorizar(&[alvo]).em_partes().1.expect("a sonda injetada mede «sem WiFi» e emite");
    assert_eq!(p.origem(), Origem::Verificada);
    assert!(p.de_sonda_injetada(), "premissa: a prova regista a proveniência");
    recusada(&p, alvo, "Verificada de sonda injetada");
    // 2. o override com uma sonda injetada inexistente
    let flag = AssumeNoWifi::da_linha_de_comando(&["--assume-no-wifi"]).expect("o argumento exato");
    let p = WifiBlockGuard::nao_suportada().autorizar_com_override(&[alvo], &flag).em_partes().1.expect("override");
    assert_eq!(p.origem(), Origem::Override);
    recusada(&p, alvo, "Override de sonda injetada");
    // 3. a premissa positiva: uma prova que não vem de sonda injetada (só loopback) abre
    let rx = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let lo = rx.local_addr().unwrap();
    let p = SaidaAutorizada::so_loopback(&[lo]).expect("loopback");
    assert!(!p.de_sonda_injetada());
    OutputManager::open(cfg_ddp(lo), &p).unwrap_or_else(|e| panic!("só loopback não é injetada e abre: {e}"));
}
