//! TD-029 R8.5c (verifier ronda 2, classe W-*): a guarda REAL, compilada SEM `cfg(test)`.
//!
//! Os testes unitários de `network_guard.rs` correm com `cfg(test)`: uma variante `#[cfg(not(test))]` de um helper
//! existiria só no binário de produção e nenhum deles a veria. Este ficheiro é um binário de integração, ou seja,
//! compila o led-hal como uma dependência normal (sem `cfg(test)`) e compara `WifiBlockGuard::real().check()` com um ORÁCULO
//! INDEPENDENTE: os mesmos comandos/ficheiros do sistema, lidos com regras escritas aqui e sem nenhuma função do
//! produto.
//!
//! Limite declarado: o teste só discrimina «sempre Ok» quando a máquina tem WiFi ativo ou em dúvida. Isso acontece
//! neste Mac (en0 ativo); um runner sem porta Wi-Fi dá Ok nos dois lados.

use led_hal::{NetworkGuard, WifiBlockGuard};
// só o `verificar` (macOS/Linux) usa o tipo do erro (accept v3 §6.2)
#[cfg(any(target_os = "macos", target_os = "linux"))]
use led_hal::NetworkPolicyError;

/// O veredito esperado: `Some(ativas)` se há WiFi ativo, `None` se não há; `duvida` se alguma ficou indeterminada.
/// Compara-o duas vezes: neste processo, e num processo-filho com o AMBIENTE LIMPO (sem as variáveis `CARGO*`), como o
/// daemon instalado corre. Uma guarda que lesse o ambiente de execução daria vereditos diferentes (R5-Rv, ronda 5).
/// Só macOS/Linux: os únicos chamadores são os testes com oráculo dessas plataformas (accept v3 §6.2).
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn comparar(ativas: Vec<String>, duvida: bool) {
    verificar(WifiBlockGuard::real().check(), &ativas, duvida);
    let filho = std::process::Command::new(std::env::current_exe().expect("o binário deste teste"))
        .args(["--exact", "filho_com_ambiente_limpo_imprime_o_veredito", "--nocapture", "--test-threads=1"])
        .env_clear()
        .env(MARCA_DO_FILHO, "1")
        .output()
        .expect("o filho corre");
    let saida = String::from_utf8_lossy(&filho.stdout).to_string() + &String::from_utf8_lossy(&filho.stderr);
    assert!(filho.status.success(), "o filho falhou: {saida}");
    let linha = saida.lines().find_map(|l| l.split_once("VEREDITO_FILHO=").map(|(_, v)| v)).unwrap_or_else(|| panic!("sem veredito: {saida}"));
    assert_eq!(linha, format!("{:?}", WifiBlockGuard::real().check()), "o veredito com o ambiente limpo é o mesmo");
}

/// A marca que distingue a corrida-filho (o ambiente é limpo, por isso nada mais a pode definir).
const MARCA_DO_FILHO: &str = "LUMYX_R85C_FILHO_AMBIENTE_LIMPO";

/// Só faz algo no processo-filho: imprime o veredito real com o ambiente limpo. Na corrida normal não faz nada.
#[test]
fn filho_com_ambiente_limpo_imprime_o_veredito() {
    if std::env::var_os(MARCA_DO_FILHO).is_some() {
        assert_eq!(std::env::vars_os().count(), 1, "o ambiente do filho tem só a marca");
        println!("VEREDITO_FILHO={:?}", WifiBlockGuard::real().check());
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn verificar(real: Result<(), NetworkPolicyError>, ativas: &[String], duvida: bool) {
    let ativas = ativas.to_vec();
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
        _ => panic!("WifiBlockGuard::real().check() real = {real:?}; oráculo: ativas={ativas:?} dúvida={duvida}"),
    }
}

#[cfg(target_os = "macos")]
#[test]
fn a_guarda_real_de_producao_concorda_com_o_oraculo_macos() {
    use std::process::Command;
    let ns = Command::new("/usr/sbin/networksetup").arg("-listallhardwareports").output().expect("networksetup");
    assert!(ns.status.success(), "networksetup tem de correr nesta máquina");
    let txt = String::from_utf8_lossy(&ns.stdout).to_string();
    let mut portas = Vec::new();
    let mut linhas = txt.lines().map(str::trim);
    while let Some(l) = linhas.next() {
        if let Some(nome) = l.strip_prefix("Hardware Port: ") {
            if let Some(d) = linhas.next().and_then(|d| d.strip_prefix("Device: ")) {
                portas.push((nome.to_lowercase(), d.to_string()));
            }
        }
    }
    // TD-040: cada porta da lista conta. Só um `type:` de cabo, sob um nome sem indício de rádio, a tira da regra.
    let (mut ativas, mut duvida) = (Vec::new(), portas.is_empty());
    for (nome, w) in &portas {
        let o = Command::new("/sbin/ifconfig").args(["-v", w]).output().expect("ifconfig");
        let txt = String::from_utf8_lossy(&o.stdout).to_string();
        let campo = |c: &str| txt.lines().map(str::trim).filter(|l| l.starts_with(c)).map(String::from).collect::<Vec<_>>();
        let tipo = campo("type:").first().cloned().unwrap_or_default();
        let radio = nome == "wi-fi" || nome == "airport" || tipo == "type: Wi-Fi";
        let suspeito = ["wi-fi", "wifi", "airport", "wlan", "wireless", "802.11"].iter().any(|i| nome.contains(i));
        if o.status.success() && !radio && !suspeito && (tipo == "type: Ethernet" || tipo == "type: IP over Thunderbolt") {
            continue;
        }
        match (o.status.success(), campo("status:").as_slice()) {
            (true, [s]) if s == "status: active" && radio => ativas.push(w.clone()),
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
