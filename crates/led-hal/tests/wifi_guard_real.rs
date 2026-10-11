//! TD-029 R8.5c (verifier ronda 2, classe W-*): a guarda REAL, compilada SEM `cfg(test)`.
//!
//! Os testes unitários de `network_guard.rs` correm com `cfg(test)`: uma variante `#[cfg(not(test))]` de um helper
//! existiria só no binário de produção e nenhum deles a veria. Este ficheiro é um binário de integração, ou seja,
//! compila o led-hal como uma dependência normal (sem `cfg(test)`) e compara `WifiBlockGuard.check()` com um ORÁCULO
//! INDEPENDENTE: os mesmos comandos/ficheiros do sistema, lidos com regras escritas aqui e sem nenhuma função do
//! produto.
//!
//! Limite declarado: o teste só discrimina «sempre Ok» quando a máquina tem WiFi ativo ou em dúvida. Isso acontece
//! neste Mac (en0 ativo); um runner sem porta Wi-Fi dá Ok nos dois lados.

use led_hal::{NetworkGuard, NetworkPolicyError, WifiBlockGuard};

/// O veredito esperado: `Some(ativas)` se há WiFi ativo, `None` se não há; `duvida` se alguma ficou indeterminada.
fn comparar(ativas: Vec<String>, duvida: bool) {
    let real = WifiBlockGuard.check();
    eprintln!("ORACULO ativas={ativas:?} duvida={duvida} · REAL={real:?}");
    match (&real, ativas.is_empty(), duvida) {
        (Err(NetworkPolicyError::WifiActive { interfaces }), false, _) => {
            let (mut a, mut b) = (interfaces.clone(), ativas.clone());
            a.sort();
            b.sort();
            assert_eq!(a, b, "interfaces ativas");
        }
        (Err(NetworkPolicyError::ProbeFailed { .. }), true, true) => {}
        (Ok(()), true, false) => {}
        _ => panic!("WifiBlockGuard.check() real = {real:?}; oráculo: ativas={ativas:?} dúvida={duvida}"),
    }
}

#[cfg(target_os = "macos")]
#[test]
fn a_guarda_real_de_producao_concorda_com_o_oraculo_macos() {
    use std::process::Command;
    let ns = Command::new("/usr/sbin/networksetup").arg("-listallhardwareports").output().expect("networksetup");
    assert!(ns.status.success(), "networksetup tem de correr nesta máquina");
    let txt = String::from_utf8_lossy(&ns.stdout).to_string();
    let mut wifi = Vec::new();
    let mut linhas = txt.lines().map(str::trim);
    while let Some(l) = linhas.next() {
        if l == "Hardware Port: Wi-Fi" || l == "Hardware Port: AirPort" {
            if let Some(d) = linhas.next().and_then(|d| d.strip_prefix("Device: ")) {
                wifi.push(d.to_string());
            }
        }
    }
    let (mut ativas, mut duvida) = (Vec::new(), false);
    for w in &wifi {
        let o = Command::new("/sbin/ifconfig").arg(w).output().expect("ifconfig");
        let estado: Vec<String> = String::from_utf8_lossy(&o.stdout).lines().map(str::trim)
            .filter(|l| l.starts_with("status:")).map(String::from).collect();
        match (o.status.success(), estado.as_slice()) {
            (true, [s]) if s == "status: active" => ativas.push(w.clone()),
            (true, [s]) if s == "status: inactive" => {}
            _ => duvida = true,
        }
    }
    comparar(ativas, duvida);
}

#[cfg(target_os = "linux")]
#[test]
fn a_guarda_real_de_producao_concorda_com_o_oraculo_linux() {
    let (mut ativas, mut duvida) = (Vec::new(), false);
    for e in std::fs::read_dir("/sys/class/net").expect("/sys/class/net") {
        let Ok(e) = e else { duvida = true; continue };
        let nome = e.file_name().to_string_lossy().to_string();
        let p = e.path();
        match std::fs::metadata(&p) {
            Err(_) => duvida = true,
            Ok(m) if !m.is_dir() => {}
            Ok(_) => {
                let uevent = std::fs::read_to_string(p.join("uevent"));
                let devtype_wlan = uevent.as_ref().map(|u| u.lines().any(|l| l.trim() == "DEVTYPE=wlan")).unwrap_or(false);
                let wifi = p.join("wireless").exists() || p.join("phy80211").exists() || nome.starts_with("wl") || devtype_wlan;
                if !wifi && uevent.is_err() {
                    duvida = true;
                } else if wifi {
                    match std::fs::read_to_string(p.join("operstate")).map(|o| o.trim().to_string()).as_deref() {
                        Ok("up") => ativas.push(nome),
                        Ok("down") | Ok("lowerlayerdown") | Ok("notpresent") => {}
                        _ => duvida = true,
                    }
                }
            }
        }
    }
    comparar(ativas, duvida);
}
