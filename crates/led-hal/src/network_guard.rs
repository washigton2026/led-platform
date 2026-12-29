//! `NetworkGuard` — WiFi-forbidden enforcement at show-start.
//!
//! ## Hardware Rule
//! > "WiFi is forbidden for live shows. Cable only."
//!
//! This module enforces that rule at the transport layer. Before a live show begins
//! (i.e. before the first frame is sent to real hardware), the guard checks that no
//! Wi-Fi interface is active on the host. If one is found, `check()` returns an error
//! describing which interface is up. The caller decides whether to abort or log a
//! critical warning and proceed.
//!
//! ## Design
//! - `NetworkGuard` is a trait: swap real enforcement for `PermissiveGuard` in tests
//!   and in environments where the check is not applicable (e.g. headless CI, Simulator).
//! - `WifiBlockGuard` is the production implementation. It uses platform-specific probes
//!   to detect active Wi-Fi interfaces.
//! - Zero dependencies beyond `std`. No async, no allocations on the hot path (check
//!   is only called at show-start, not per-frame).

use std::fmt;

// ── Error type ────────────────────────────────────────────────────────────────

/// Returned when a network policy violation is detected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetworkPolicyError {
    /// One or more Wi-Fi interfaces were found active.
    ///
    /// The `interfaces` field lists every active wireless interface by name
    /// (e.g. `["en0"]` on macOS, `["wlan0"]` on Linux).
    WifiActive { interfaces: Vec<String> },

    /// There is **no probe for this platform** (neither macOS nor Linux). Since TD-040 (Q4) the
    /// guard issues no proof here, so opening a network output is refused unless the operator
    /// affirms it with `--assume-no-wifi`. (ADR-0005 «Consequências» had first decided it as non-fatal.)
    ///
    /// It is **not** used when a probe exists and fails: that is [`Self::ProbeFailed`].
    ProbeUnavailable { reason: String },

    /// The platform **is supported**, but its probe failed to run (TD-029). Nothing can be
    /// concluded — neither "WiFi is on" nor "WiFi is off": the caller must treat it as
    /// a refusal unless the operator explicitly affirms otherwise.
    ProbeFailed { probe: &'static str, error: String },
}

impl fmt::Display for NetworkPolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetworkPolicyError::WifiActive { interfaces } => write!(
                f,
                "[LUMYX CRITICAL] WiFi active on interface(s): {}. \
                 Disable WiFi before starting a live show (Hardware Rule).",
                interfaces.join(", ")
            ),
            NetworkPolicyError::ProbeUnavailable { reason } => write!(
                f,
                "[LUMYX WARNING] WiFi check unavailable ({reason}). \
                 Cannot enforce WiFi-forbidden rule — verify manually."
            ),
            NetworkPolicyError::ProbeFailed { probe, error } => write!(
                f,
                "[LUMYX CRITICAL] WiFi probe `{probe}` failed ({error}). \
                 The WiFi-forbidden rule could not be verified on a supported platform."
            ),
        }
    }
}

impl std::error::Error for NetworkPolicyError {}

// ── Trait ─────────────────────────────────────────────────────────────────────

/// Checks that network conditions satisfy the LUMYX hardware policy before show-start.
///
/// Call `check()` once, before the first frame is sent to real hardware. In test
/// environments, use `PermissiveGuard` to bypass the check. In simulators, use
/// `PermissiveGuard`. In production, use `WifiBlockGuard`.
pub trait NetworkGuard: Send + Sync {
    /// Returns `Ok(())` if the network policy is satisfied, or an error describing
    /// the violation.
    ///
    /// This is called once at show-start, NOT per-frame. It may spawn a process to
    /// inspect network state.
    fn check(&self) -> Result<(), NetworkPolicyError>;

    /// Human-readable name of this guard (for logging).
    fn name(&self) -> &'static str;
}

// ── PermissiveGuard (always passes — for tests + simulator) ──────────────────

/// A `NetworkGuard` that always allows the show to proceed.
///
/// Use in:
/// - Unit and integration tests
/// - CI environments (no real hardware)
/// - `SimulatorDevice`-only shows
/// - Platforms where network inspection is not supported
pub struct PermissiveGuard;

impl NetworkGuard for PermissiveGuard {
    fn check(&self) -> Result<(), NetworkPolicyError> {
        Ok(())
    }

    fn name(&self) -> &'static str {
        "PermissiveGuard (no enforcement)"
    }
}

// ── WifiBlockGuard (production enforcement) ───────────────────────────────────

/// A `NetworkGuard` that fails if any Wi-Fi interface is active.
///
/// ## Platform support
/// | Platform | Probe method |
/// |---|---|
/// | macOS | `networksetup -listallhardwareports` + `ifconfig -v <iface>` `type:` and `status:` of EVERY listed port |
/// | Linux | `/sys/class/net/*`: a directory is Wi-Fi if it has `wireless/`, `phy80211/`, `DEVTYPE=wlan` in `uevent`, or a `wl*` name; its state comes from `operstate` |
/// | Other | none: `ProbeUnavailable` (blocks; the operator may assert with `--assume-no-wifi`) |
///
/// Fail-closed on macOS and Linux (TD-029, R8.5b/R8.5c): only an interface PROVEN active is `WifiActive`
/// (never unblocked by the override); anything that cannot be read or recognised — a probe that fails to
/// run, an `ifconfig` that fails or has no `status:`, an unreadable or unknown `operstate`, an unreadable
/// `read_dir` entry or `metadata` — is INDETERMINATE and returns `ProbeFailed` (blocks; the operator may
/// assert with `--assume-no-wifi`). Entries of `/sys/class/net` that are not directories (e.g.
/// `bonding_masters`) are not interfaces. Not covered on Linux: a radio that shows none of the four signals.
///
/// macOS (TD-040): an empty or unrecognised port list, a port without `Device`, a `Device` without a port, contradictory
/// `type:` or `status:` lines, and an active port whose `type:` is not a known cable are INDETERMINATE too. Not covered: an
/// interface that `networksetup` does not list at all (including a list cut short at a block boundary), and a radio that
/// reports `type: Ethernet` under a name with no hint of radio.
///
/// TD-040 (Q8 (i)): the guard has a SOURCE. Production builds it with [`WifiBlockGuard::real`] — the platform probe
/// above. Tests inject the same pure rules over a fixture (`com_sysfs`, `com_comandos`) or the unsupported-platform
/// answer (`nao_suportada`, P1); a structural test (`saida_autorizada`) fixes that no production source of the
/// workspace calls them. The source is named in [`NetworkGuard::name`], so the journal says which one measured.
pub struct WifiBlockGuard {
    fonte: Fonte,
}

/// Uma linha de `networksetup -listallhardwareports` injetada (a lista de portas, ou o erro da corrida).
type Portas = std::sync::Arc<dyn Fn() -> Result<String, NetworkPolicyError> + Send + Sync>;
/// Um `ifconfig <iface>` injetado: `None` se não correu, `Some((exit ok, stdout))` caso contrário.
type Ifconfig = std::sync::Arc<dyn Fn(&str) -> Option<(bool, String)> + Send + Sync>;

/// De onde vem a medição. Só `Real` em produção (estrutural `nenhuma_fonte_injetada_em_producao`).
enum Fonte {
    /// A sonda da plataforma (`probe_wifi`).
    Real,
    /// A regra Linux sobre um diretório com o formato de `/sys/class/net`.
    Sysfs(std::path::PathBuf),
    /// A regra macOS com as duas corridas por parâmetro.
    Comandos { portas: Portas, ifconfig: Ifconfig },
    /// A resposta de uma plataforma sem sonda (D1).
    NaoSuportada,
}

impl WifiBlockGuard {
    /// A guarda de produção: a sonda da plataforma.
    /// TD-040 adenda 4 (P-a, proveniência): `true` sse esta guarda mede com a sonda REAL do SO. Decide-se pela `Fonte`,
    /// um campo privado que só os construtores deste módulo escrevem — nunca pelo nome (`name()`), que é só texto.
    pub(crate) fn sonda_real(&self) -> bool {
        match self.fonte {
            Fonte::Real => true,
            Fonte::Sysfs(_) | Fonte::Comandos { .. } | Fonte::NaoSuportada => false,
        }
    }

    pub fn real() -> Self {
        WifiBlockGuard { fonte: Fonte::Real }
    }

    /// Só testes: a regra Linux sobre `raiz` (um diretório com o formato de `/sys/class/net`).
    pub fn com_sysfs(raiz: std::path::PathBuf) -> Self {
        WifiBlockGuard { fonte: Fonte::Sysfs(raiz) }
    }

    /// Só testes: a regra macOS com a corrida do `networksetup` e as do `ifconfig` por parâmetro.
    pub fn com_comandos(portas: Portas, ifconfig: Ifconfig) -> Self {
        WifiBlockGuard { fonte: Fonte::Comandos { portas, ifconfig } }
    }

    /// Só testes (P1): a resposta de uma plataforma sem sonda. Nunca emite prova sem o override (Q4).
    pub fn nao_suportada() -> Self {
        WifiBlockGuard { fonte: Fonte::NaoSuportada }
    }
}

impl NetworkGuard for WifiBlockGuard {
    fn check(&self) -> Result<(), NetworkPolicyError> {
        match &self.fonte {
            Fonte::Real => probe_wifi(),
            Fonte::Sysfs(raiz) => probe_sysfs(raiz),
            Fonte::Comandos { portas, ifconfig } => probe_macos_com(|| portas(), |i| ifconfig(i)),
            Fonte::NaoSuportada => Err(NetworkPolicyError::ProbeUnavailable {
                reason: "sonda injetada: plataforma nao suportada".to_string(),
            }),
        }
    }

    fn name(&self) -> &'static str {
        match &self.fonte {
            Fonte::Real => "WifiBlockGuard (WiFi-forbidden enforcement)",
            Fonte::Sysfs(_) => "WifiBlockGuard [sonda injetada: sysfs]",
            Fonte::Comandos { .. } => "WifiBlockGuard [sonda injetada: comandos macOS]",
            Fonte::NaoSuportada => "WifiBlockGuard [sonda injetada: nao suportada]",
        }
    }
}

// ── Platform probes ───────────────────────────────────────────────────────────

fn probe_wifi() -> Result<(), NetworkPolicyError> {
    #[cfg(target_os = "macos")]
    return probe_macos();

    #[cfg(target_os = "linux")]
    return probe_linux();

    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    return Err(NetworkPolicyError::ProbeUnavailable {
        reason: format!(
            "unsupported platform '{}' — WiFi check not implemented",
            std::env::consts::OS
        ),
    });
}

// ── Estado de uma interface WiFi (TD-029, R8.5b — decisões do operador (a) e (b)) ─────────────
//
// Fail-closed: só estados RECONHECIDOS como «desligado» deixam passar. Tudo o que não se consegue
// ler, ou não se reconhece, é INDETERMINADO — a classe «sonda falhada» (`ProbeFailed`): bloqueia por
// omissão, e o operador pode afirmar com `--assume-no-wifi` (D2). Uma interface comprovadamente
// ATIVA é `WifiActive`, que o override nunca desbloqueia (ADR-0005).

/// O que a sonda conseguiu saber de UMA interface WiFi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EstadoWifi {
    /// Comprovadamente ativa.
    Ativa,
    /// Comprovadamente desligada.
    Desligada,
    /// Não se sabe — tratada como possivelmente ligada.
    Indeterminada,
}

/// Junta os estados das interfaces num veredito: ativa vence indeterminada, que vence desligada.
fn veredito_wifi(
    sonda: &'static str,
    estados: Vec<(String, EstadoWifi, String)>,
) -> Result<(), NetworkPolicyError> {
    let ativas: Vec<String> =
        estados.iter().filter(|(_, e, _)| *e == EstadoWifi::Ativa).map(|(n, _, _)| n.clone()).collect();
    if !ativas.is_empty() {
        return Err(NetworkPolicyError::WifiActive { interfaces: ativas });
    }
    let indeterminadas: Vec<String> = estados
        .iter()
        .filter(|(_, e, _)| *e == EstadoWifi::Indeterminada)
        .map(|(n, _, porque)| format!("{n}={porque}"))
        .collect();
    if !indeterminadas.is_empty() {
        return Err(NetworkPolicyError::ProbeFailed {
            probe: sonda,
            error: format!("estado WiFi indeterminado: {}", indeterminadas.join(", ")),
        });
    }
    Ok(())
}

/// macOS: a sonda real — `probe_macos_com` com o `networksetup` e o `ifconfig` do sistema.
#[cfg(target_os = "macos")]
fn probe_macos() -> Result<(), NetworkPolicyError> {
    probe_macos_com(networksetup_real, ifconfig_real)
}

/// macOS: `networksetup -listallhardwareports` (a lista de portas, ou `ProbeFailed`). Só corre o comando; o
/// que a corrida significa é decidido por [`portas_da_corrida`] (testada com saídas reais capturadas).
#[cfg(target_os = "macos")]
fn networksetup_real() -> Result<String, NetworkPolicyError> {
    portas_da_corrida(std::process::Command::new("/usr/sbin/networksetup").arg("-listallhardwareports").output())
}

/// macOS: o resultado de correr o `networksetup`: não correr ou sair com erro é `ProbeFailed`; senão, o stdout.
#[cfg(any(test, target_os = "macos"))]
fn portas_da_corrida(corrida: std::io::Result<std::process::Output>) -> Result<String, NetworkPolicyError> {
    let saida = corrida.map_err(|e| NetworkPolicyError::ProbeFailed {
        probe: "networksetup -listallhardwareports",
        error: e.to_string(),
    })?;
    if !saida.status.success() {
        return Err(NetworkPolicyError::ProbeFailed {
            probe: "networksetup -listallhardwareports",
            error: format!("exit status {}", saida.status),
        });
    }
    Ok(String::from_utf8_lossy(&saida.stdout).to_string())
}

/// macOS: `ifconfig -v <iface>` (o `-v` traz o `type:`) — `None` se não correu; `Some((exit ok, stdout))` caso contrário. Só corre o comando;
/// a leitura da corrida é [`ifconfig_da_corrida`].
#[cfg(target_os = "macos")]
fn ifconfig_real(iface: &str) -> Option<(bool, String)> {
    ifconfig_da_corrida(std::process::Command::new("/sbin/ifconfig").args(["-v", iface]).output())
}

/// macOS: o resultado de correr o `ifconfig`: `None` se não correu, senão `(exit ok, stdout)` — o exit nunca se perde.
#[cfg(any(test, target_os = "macos"))]
fn ifconfig_da_corrida(corrida: std::io::Result<std::process::Output>) -> Option<(bool, String)> {
    let o = corrida.ok()?;
    Some((o.status.success(), String::from_utf8_lossy(&o.stdout).to_string()))
}

/// macOS: a regra inteira, com as duas sondas por PARÂMETRO (o padrão do `run_com`; TD-029 R8.5c).
/// Consulta CADA porta da lista, não só as que se chamam «Wi-Fi» (TD-040): quem diz o que a porta é, é o `type:`
/// do `ifconfig -v` ([`estado_porta_macos`]). Uma lista sem portas não é «sem WiFi»: é uma sonda que não mediu.
fn probe_macos_com(
    listar_portas: impl FnOnce() -> Result<String, NetworkPolicyError>,
    ifconfig: impl Fn(&str) -> Option<(bool, String)>,
) -> Result<(), NetworkPolicyError> {
    let portas = portas_macos(&listar_portas()?);
    if portas.is_empty() {
        return Err(NetworkPolicyError::ProbeFailed {
            probe: "networksetup -listallhardwareports",
            error: "nenhuma porta reconhecida na lista".to_string(),
        });
    }
    let estados = portas
        .into_iter()
        .map(|(porta, device)| {
            let Some(iface) = device else {
                return (format!("«{porta}»"), EstadoWifi::Indeterminada, "porta sem Device".to_string());
            };
            let saida = ifconfig(&iface);
            let (estado, porque) = estado_porta_macos(&porta, saida.as_ref().map(|(ok, t)| (*ok, t.as_str())));
            (iface, estado, porque)
        })
        .collect();
    veredito_wifi("ifconfig", estados)
}

/// Lê o `networksetup -listallhardwareports`: TODAS as portas, pelo nome, com o seu `Device` (`None` se a linha falta
/// ou vem vazia). Um `Device` sem porta, ou a mais num bloco, não se perde: fica com o nome [`SEM_PORTA`]. Um bloco:
/// ```text
/// Hardware Port: Wi-Fi
/// Device: en0
/// Ethernet Address: xx:xx:xx:xx:xx:xx
/// ```
fn portas_macos(output: &str) -> Vec<(String, Option<String>)> {
    let mut portas: Vec<(String, Option<String>)> = Vec::new();
    for linha in output.lines().map(str::trim) {
        if let Some(nome) = linha.strip_prefix("Hardware Port:") {
            portas.push((nome.trim().to_string(), None));
        } else if let Some(device) = linha.strip_prefix("Device:").map(str::trim).filter(|d| !d.is_empty()) {
            match portas.last_mut() {
                Some((_, por_preencher @ None)) => *por_preencher = Some(device.to_string()),
                _ => portas.push((SEM_PORTA.to_string(), Some(device.to_string()))),
            }
        }
    }
    portas
}

/// macOS: o nome dado a um `Device` que não pertence a nenhuma porta da lista.
const SEM_PORTA: &str = "(Device sem porta)";

/// macOS: os `type:` do `ifconfig -v` RECONHECIDOS como cabo. Qualquer outro, ou nenhum, não prova que é cabo.
const TIPOS_DE_CABO: [&str; 2] = ["Ethernet", "IP over Thunderbolt"];

/// macOS: nomes de porta que sugerem rádio, em minúsculas. Um adaptador com driver próprio pode dizer
/// `type: Ethernet`; o nome sozinho não prova que é WiFi, mas impede que se dê por cabo.
const INDICIOS_DE_RADIO: [&str; 6] = ["wi-fi", "wifi", "airport", "wlan", "wireless", "802.11"];

/// macOS: o estado, para a regra do WiFi, de UMA porta da lista.
/// - É WiFi (nome «Wi-Fi»/«AirPort», ou `type: Wi-Fi`): vale o `status:`.
/// - É cabo (tipo reconhecido e nome sem indício de rádio): não conta, como desligada.
/// - Não se sabe: só o `status: inactive` a deixa passar; ativa ou ilegível é INDETERMINADA, nunca `Ativa`, porque
///   não está PROVADO que é WiFi (o operador pode afirmar com `--assume-no-wifi`).
/// - `type:` contraditórios, ou um `Device` sem porta ([`SEM_PORTA`]): a resposta não se percebe, e nem inativa passa. Só um
///   WiFi provado ativo (pelo nome da porta, ou por um `type:` único) continua a ser `Ativa`.
fn estado_porta_macos(porta: &str, saida: Option<(bool, &str)>) -> (EstadoWifi, String) {
    let (estado, porque) = estado_ifconfig(saida);
    let tipos = saida.filter(|(ok, _)| *ok).map(|(_, texto)| valores(texto, "type:")).unwrap_or_default();
    let tipo = if tipos.len() == 1 { Some(tipos[0]) } else { None };
    let e_wifi = porta.eq_ignore_ascii_case("wi-fi") || porta.eq_ignore_ascii_case("airport") || tipo == Some("Wi-Fi");
    if !(e_wifi && estado == EstadoWifi::Ativa) {
        if tipos.len() > 1 {
            return (EstadoWifi::Indeterminada, format!("type: contraditorio ({}); {porque}", tipos.join(" / ")));
        }
        if porta == SEM_PORTA {
            return (EstadoWifi::Indeterminada, format!("Device sem porta na lista; {porque}"));
        }
    }
    if e_wifi {
        return (estado, porque);
    }
    let nome = porta.to_lowercase();
    let parece_radio = INDICIOS_DE_RADIO.iter().any(|i| nome.contains(i));
    if !parece_radio && tipo.is_some_and(|t| TIPOS_DE_CABO.contains(&t)) {
        return (EstadoWifi::Desligada, "cabo".to_string());
    }
    match estado {
        EstadoWifi::Desligada => (estado, porque),
        EstadoWifi::Ativa | EstadoWifi::Indeterminada => (
            EstadoWifi::Indeterminada,
            format!("porta «{porta}» de tipo {} nao reconhecida como cabo; {porque}", tipo.unwrap_or("ausente")),
        ),
    }
}

/// macOS: o estado de uma interface a partir do resultado do `ifconfig <iface>`.
/// `None` = o `ifconfig` não correu; `Some((ok, stdout))` caso contrário.
fn estado_ifconfig(saida: Option<(bool, &str)>) -> (EstadoWifi, String) {
    let Some((ok, texto)) = saida else {
        return (EstadoWifi::Indeterminada, "ifconfig nao correu".into());
    };
    if !ok {
        return (EstadoWifi::Indeterminada, "ifconfig com exit != 0".into());
    }
    match valores(texto, "status:")[..] {
        ["active"] => (EstadoWifi::Ativa, "status: active".into()),
        ["inactive"] => (EstadoWifi::Desligada, "status: inactive".into()),
        [_, _, ..] => (EstadoWifi::Indeterminada, "linhas status: contraditorias".into()),
        _ => (EstadoWifi::Indeterminada, "sem linha status: reconhecida".into()),
    }
}

/// macOS: os valores DISTINTOS das linhas `<chave> <valor>` do `ifconfig`, pela ordem em que aparecem. Mais do que um é uma
/// resposta contraditória: quem chama não escolhe a primeira.
fn valores<'a>(texto: &'a str, chave: &str) -> Vec<&'a str> {
    let mut vistos = Vec::new();
    for v in texto.lines().filter_map(|l| l.trim().strip_prefix(chave)).map(str::trim) {
        if !vistos.contains(&v) {
            vistos.push(v);
        }
    }
    vistos
}

/// Linux: os estados de `operstate` RECONHECIDOS como desligado. Só `up` é ativo.
const OPERSTATE_DESLIGADO: [&str; 3] = ["down", "lowerlayerdown", "notpresent"];

/// Linux: o estado de uma interface WiFi a partir do `operstate` lido (`None` = ilegível).
fn estado_operstate(lido: Option<&str>) -> (EstadoWifi, String) {
    match lido.map(str::trim) {
        None => (EstadoWifi::Indeterminada, "operstate ilegivel".into()),
        Some("up") => (EstadoWifi::Ativa, "up".into()),
        Some(s) if OPERSTATE_DESLIGADO.contains(&s) => (EstadoWifi::Desligada, s.into()),
        Some(s) => (EstadoWifi::Indeterminada, s.into()),
    }
}

/// Linux: a interface é WiFi? Basta UM sinal: `wireless/`, `phy80211/`, `DEVTYPE=wlan` no
/// `uevent`, ou nome começado por `wl` (wlan*, wlp*, wlx*). Um `uevent` ilegível numa interface sem
/// nenhum outro sinal é DÚVIDA — devolvida como `None`, e quem chama trata-a como indeterminada.
fn e_wifi_linux(nome: &str, tem_wireless: bool, tem_phy80211: bool, uevent: Option<&str>) -> Option<bool> {
    if tem_wireless || tem_phy80211 || nome.starts_with("wl") {
        return Some(true);
    }
    uevent.map(|u| u.lines().any(|l| l.trim() == "DEVTYPE=wlan"))
}

/// Linux: o que se leu de UMA entrada de `/sys/class/net`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum EntradaSysfs {
    /// Não é diretório (ex.: `bonding_masters`, um ficheiro do módulo bonding): não é interface.
    NaoDiretorio,
    /// Não se conseguiu saber o que é (metadata ilegível, ex.: symlink pendurado) — fica INDETERMINADA.
    Ilegivel { nome: String, porque: String },
    /// Um diretório de interface, com os sinais já lidos.
    Interface { nome: String, wireless: bool, phy80211: bool, uevent: Option<String>, operstate: Option<String> },
}

/// Linux: lê uma entrada. Só DIRETÓRIOS (seguindo o symlink — em /sys/class/net cada interface é um
/// symlink para o diretório do dispositivo) contam como interface (R8.5c, `bonding_masters`).
fn ler_entrada(p: &std::path::Path, nome: String) -> EntradaSysfs {
    use std::fs;
    match fs::metadata(p) {
        Err(_) => EntradaSysfs::Ilegivel { nome, porque: "metadata ilegivel".into() },
        Ok(m) if !m.is_dir() => EntradaSysfs::NaoDiretorio,
        Ok(_) => EntradaSysfs::Interface {
            wireless: p.join("wireless").exists(),
            phy80211: p.join("phy80211").exists(),
            uevent: fs::read_to_string(p.join("uevent")).ok(),
            operstate: fs::read_to_string(p.join("operstate")).ok(),
            nome,
        },
    }
}

/// Linux: a regra sobre as entradas já lidas — as leituras chegam por PARÂMETRO, por isso uma entrada
/// de `read_dir` ilegível é testável sem injeção no binário (H11 da ronda 14).
fn classificar_entradas(
    sonda: &'static str,
    entradas: impl Iterator<Item = std::io::Result<EntradaSysfs>>,
) -> Result<(), NetworkPolicyError> {
    let mut estados = Vec::new();
    for entrada in entradas {
        match entrada {
            // Uma entrada ilegível não pode desaparecer em silêncio: pode ser a interface WiFi.
            Err(_) => estados.push(("?".to_string(), EstadoWifi::Indeterminada, "entrada de read_dir ilegivel".to_string())),
            Ok(EntradaSysfs::NaoDiretorio) => continue,
            Ok(EntradaSysfs::Ilegivel { nome, porque }) => estados.push((nome, EstadoWifi::Indeterminada, porque)),
            Ok(EntradaSysfs::Interface { nome, wireless, phy80211, uevent, operstate }) => {
                match e_wifi_linux(&nome, wireless, phy80211, uevent.as_deref()) {
                    Some(false) => continue,
                    None => estados.push((nome, EstadoWifi::Indeterminada, "uevent ilegivel".to_string())),
                    Some(true) => {
                        let (estado, porque) = estado_operstate(operstate.as_deref());
                        estados.push((nome, estado, porque));
                    }
                }
            }
        }
    }
    veredito_wifi(sonda, estados)
}

/// Linux: a regra inteira sobre um diretório com o formato de `/sys/class/net`. O `probe_linux` passa a
/// raiz real; os testes passam um diretório temporário.
fn probe_sysfs(raiz: &std::path::Path) -> Result<(), NetworkPolicyError> {
    const SONDA: &str = "sysfs /sys/class/net";

    if !raiz.exists() {
        return Err(NetworkPolicyError::ProbeFailed { probe: SONDA, error: format!("{} not found", raiz.display()) });
    }
    let entradas = std::fs::read_dir(raiz).map_err(|e| NetworkPolicyError::ProbeFailed {
        probe: SONDA,
        error: format!("read_dir: {e}"),
    })?;
    classificar_entradas(SONDA, mapear_entradas(entradas, ler_dir_entry))
}

/// Linux: cada entrada do `read_dir` → `EntradaSysfs`, pela ordem. Um `Err` do `read_dir` continua `Err` na MESMA
/// posição — nunca desaparece nem vira outra coisa (H11; B1/B2 do falsificador R8.5c).
fn mapear_entradas<E>(
    entradas: impl Iterator<Item = std::io::Result<E>>,
    ler: impl Fn(E) -> EntradaSysfs,
) -> impl Iterator<Item = std::io::Result<EntradaSysfs>> {
    entradas.map(move |r| r.map(&ler))
}

/// Linux: uma entrada real do `read_dir` — o caminho (o symlink, que `ler_entrada` segue) e o nome.
fn ler_dir_entry(e: std::fs::DirEntry) -> EntradaSysfs {
    ler_entrada(&e.path(), e.file_name().to_string_lossy().to_string())
}

/// Linux: a raiz real das interfaces de rede.
#[cfg(any(test, target_os = "linux"))]
const RAIZ_SYSFS: &str = "/sys/class/net";

/// Linux: a sonda real — `probe_sysfs` sobre `RAIZ_SYSFS`, sem nada à volta (L2/L3/L6 da ronda 14).
#[cfg(target_os = "linux")]
fn probe_linux() -> Result<(), NetworkPolicyError> {
    probe_sysfs(std::path::Path::new(RAIZ_SYSFS))
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── TD-029 R8.5b: estados por tabela (fail-closed) ───────────────────────

    #[test]
    fn operstate_por_tabela_so_up_e_ativo_e_so_tres_sao_desligados() {
        use EstadoWifi::*;
        let tabela: [(Option<&str>, EstadoWifi); 13] = [
            (Some("up"), Ativa),
            (Some("up\n"), Ativa),
            (Some("down"), Desligada),
            (Some("lowerlayerdown"), Desligada),
            (Some("notpresent"), Desligada),
            (Some("dormant"), Indeterminada),
            (Some("unknown"), Indeterminada),
            (Some("testing"), Indeterminada),
            (Some("valor-inventado-pelo-kernel-2031"), Indeterminada),
            (Some(""), Indeterminada),
            (Some("UP"), Indeterminada),
            (Some("down-ish"), Indeterminada),
            (None, Indeterminada),
        ];
        for (lido, esperado) in tabela {
            assert_eq!(estado_operstate(lido).0, esperado, "operstate {lido:?}");
        }
    }

    #[test]
    fn deteccao_de_wifi_quatro_sinais_isolados_e_combinados() {
        // (nome, wireless/, phy80211/, uevent, esperado)
        type Linha<'a> = (&'a str, bool, bool, Option<&'a str>, Option<bool>);
        let tabela: [Linha; 14] = [
            ("eth0", true, false, Some("INTERFACE=eth0\n"), Some(true)),
            ("eth0", false, true, Some("INTERFACE=eth0\n"), Some(true)),
            ("eth0", false, false, Some("DEVTYPE=wlan\nINTERFACE=eth0\n"), Some(true)),
            ("wlan0", false, false, Some("INTERFACE=wlan0\n"), Some(true)),
            ("wlp2s0", false, false, Some(""), Some(true)),
            ("wlx00c0ca123456", false, false, None, Some(true)),
            ("wlan0", true, true, Some("DEVTYPE=wlan\n"), Some(true)),
            ("enp3s0", true, false, Some("DEVTYPE=wlan\n"), Some(true)),
            ("eth0", false, false, Some("INTERFACE=eth0\n"), Some(false)),
            ("en0", false, false, Some("INTERFACE=en0\n"), Some(false)),
            ("enp3s0", false, false, Some("DEVTYPE=ethernet\n"), Some(false)),
            ("eth1", false, false, Some("DEVTYPE=wlanx\n"), Some(false)),
            ("lo", false, false, Some("INTERFACE=lo\n"), Some(false)),
            ("eth0", false, false, None, None),
        ];
        for (nome, w, p, u, esperado) in tabela {
            assert_eq!(e_wifi_linux(nome, w, p, u), esperado, "{nome} wireless={w} phy={p} uevent={u:?}");
        }
    }

    /// (nome, wireless/, phy80211/, uevent, operstate) de uma interface no sysfs de teste.
    type Iface<'a> = (&'a str, bool, bool, Option<&'a str>, Option<&'a str>);

    /// Um diretório com o formato de /sys/class/net, construído a partir de uma lista de interfaces.
    struct Sysfs(std::path::PathBuf);
    impl Sysfs {
        fn novo(ifaces: &[Iface]) -> Self {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static N: AtomicUsize = AtomicUsize::new(0);
            let raiz = std::env::temp_dir()
                .join(format!("lumyx-sysfs-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
            let _ = std::fs::remove_dir_all(&raiz);
            for (nome, wireless, phy, uevent, operstate) in ifaces {
                let d = raiz.join(nome);
                std::fs::create_dir_all(&d).unwrap();
                if *wireless { std::fs::create_dir_all(d.join("wireless")).unwrap(); }
                if *phy { std::fs::create_dir_all(d.join("phy80211")).unwrap(); }
                if let Some(u) = uevent { std::fs::write(d.join("uevent"), u).unwrap(); }
                if let Some(o) = operstate { std::fs::write(d.join("operstate"), o).unwrap(); }
            }
            std::fs::create_dir_all(&raiz).unwrap();
            Sysfs(raiz)
        }
    }
    impl Drop for Sysfs {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn classe(r: &Result<(), NetworkPolicyError>) -> &'static str {
        match r {
            Ok(()) => "ok",
            Err(NetworkPolicyError::WifiActive { .. }) => "wifi_ativo",
            Err(NetworkPolicyError::ProbeFailed { .. }) => "sonda_falhada",
            Err(NetworkPolicyError::ProbeUnavailable { .. }) => "nao_suportada",
        }
    }

    #[test]
    fn probe_sysfs_por_operstate_numa_interface_wifi_real_em_disco() {
        let eth = ("eth0", false, false, Some("INTERFACE=eth0\n"), Some("up\n"));
        for (operstate, esperado) in [
            (Some("up\n"), "wifi_ativo"),
            (Some("down\n"), "ok"),
            (Some("lowerlayerdown\n"), "ok"),
            (Some("notpresent\n"), "ok"),
            (Some("dormant\n"), "sonda_falhada"),
            (Some("unknown\n"), "sonda_falhada"),
            (Some("testing\n"), "sonda_falhada"),
            (Some("inventado\n"), "sonda_falhada"),
            (None, "sonda_falhada"),
        ] {
            let fs = Sysfs::novo(&[eth, ("wlan0", true, true, Some("DEVTYPE=wlan\n"), operstate)]);
            let r = probe_sysfs(&fs.0);
            assert_eq!(classe(&r), esperado, "wlan0 operstate={operstate:?} → {r:?}");
            if esperado == "sonda_falhada" {
                let Err(NetworkPolicyError::ProbeFailed { error, .. }) = &r else { unreachable!() };
                assert!(error.contains("wlan0"), "a interface indeterminada é nomeada: {error}");
            }
        }
    }

    #[test]
    fn probe_sysfs_cada_sinal_isolado_torna_a_interface_wifi() {
        // Interface com nome de cabo e operstate dormant: só é bloqueada se for vista como WiFi.
        for (nome, w, p, u, esperado) in [
            ("eth0", true, false, Some("INTERFACE=eth0\n"), "sonda_falhada"),
            ("eth0", false, true, Some("INTERFACE=eth0\n"), "sonda_falhada"),
            ("eth0", false, false, Some("DEVTYPE=wlan\n"), "sonda_falhada"),
            ("wlx00c0ca123456", false, false, Some("INTERFACE=x\n"), "sonda_falhada"),
            ("eth0", false, false, Some("INTERFACE=eth0\n"), "ok"),
            ("eth0", false, false, None, "sonda_falhada"), // dúvida → indeterminada
        ] {
            let fs = Sysfs::novo(&[(nome, w, p, u, Some("dormant\n"))]);
            assert_eq!(classe(&probe_sysfs(&fs.0)), esperado, "{nome} w={w} p={p} u={u:?}");
        }
    }

    #[test]
    fn probe_sysfs_ativa_vence_indeterminada_e_cabo_ativo_nao_conta() {
        let fs = Sysfs::novo(&[
            ("wlan0", true, false, Some(""), Some("dormant\n")),
            ("wlp2s0", false, true, Some(""), Some("up\n")),
            ("eth0", false, false, Some("INTERFACE=eth0\n"), Some("up\n")),
        ]);
        match probe_sysfs(&fs.0) {
            Err(NetworkPolicyError::WifiActive { interfaces }) => assert_eq!(interfaces, vec!["wlp2s0".to_string()]),
            outro => panic!("WiFi comprovadamente ativo tem de ser WifiActive (o override nunca o desbloqueia): {outro:?}"),
        }
        let fs = Sysfs::novo(&[("eth0", false, false, Some("INTERFACE=eth0\n"), Some("up\n"))]);
        assert_eq!(classe(&probe_sysfs(&fs.0)), "ok", "só cabo, ativo: não há WiFi");
        let ausente = std::env::temp_dir().join("lumyx-sysfs-que-nao-existe");
        assert_eq!(classe(&probe_sysfs(&ausente)), "sonda_falhada", "raiz ausente é sonda falhada (D3)");
    }

    #[test]
    fn ifconfig_por_tabela_erro_nunca_e_desligado() {
        use EstadoWifi::*;
        let ativo = "en0: flags=8863<UP>\n\tstatus: active\n";
        let inativo = "en0: flags=8822<BROADCAST>\n\tstatus: inactive\n";
        let tabela: [(Option<(bool, &str)>, EstadoWifi); 7] = [
            (Some((true, ativo)), Ativa),
            (Some((true, inativo)), Desligada),
            (Some((true, "en0: flags=8863<UP>\n")), Indeterminada),
            (Some((true, "\tstatus: activeX\n")), Indeterminada),
            (Some((false, ativo)), Indeterminada),
            (Some((false, inativo)), Indeterminada),
            (None, Indeterminada),
        ];
        for (saida, esperado) in tabela {
            assert_eq!(estado_ifconfig(saida).0, esperado, "{saida:?}");
        }
    }

    #[test]
    fn veredito_ativa_vence_indeterminada_que_vence_desligada() {
        use EstadoWifi::*;
        let e = |v: &[(&str, EstadoWifi)]| {
            classe(&veredito_wifi("t", v.iter().map(|(n, s)| (n.to_string(), *s, "x".to_string())).collect()))
        };
        assert_eq!(e(&[]), "ok");
        assert_eq!(e(&[("a", Desligada)]), "ok");
        assert_eq!(e(&[("a", Desligada), ("b", Indeterminada)]), "sonda_falhada");
        assert_eq!(e(&[("a", Indeterminada), ("b", Ativa)]), "wifi_ativo");
    }

    // ── PermissiveGuard ───────────────────────────────────────────────────────

    #[test]
    fn permissive_guard_always_passes() {
        let g = PermissiveGuard;
        assert!(g.check().is_ok(), "PermissiveGuard must always pass");
        assert_eq!(g.name(), "PermissiveGuard (no enforcement)");
    }

    // ── NetworkPolicyError display ────────────────────────────────────────────

    #[test]
    fn error_wifi_active_displays_interface_names() {
        let err = NetworkPolicyError::WifiActive {
            interfaces: vec!["en0".into(), "en1".into()],
        };
        let msg = err.to_string();
        assert!(msg.contains("en0"), "must name the interface: {msg}");
        assert!(msg.contains("en1"), "must name both interfaces: {msg}");
        assert!(msg.contains("CRITICAL"), "must be flagged as critical: {msg}");
        assert!(msg.contains("WiFi"), "must mention WiFi: {msg}");
    }

    #[test]
    fn error_probe_unavailable_displays_reason() {
        let err = NetworkPolicyError::ProbeUnavailable {
            reason: "test reason".into(),
        };
        let msg = err.to_string();
        assert!(msg.contains("WARNING"), "must be a warning: {msg}");
        assert!(msg.contains("test reason"), "must include reason: {msg}");
    }

    /// TD-029: a failed probe on a supported platform is CRITICAL, names the probe and
    /// the error, and is distinct from "no probe for this platform".
    #[test]
    fn error_probe_failed_is_critical_and_names_probe_and_error() {
        let err = NetworkPolicyError::ProbeFailed {
            probe: "sysfs /sys/class/net",
            error: "read_dir: permission denied".into(),
        };
        let msg = err.to_string();
        assert!(msg.contains("CRITICAL"), "must be critical, not a warning: {msg}");
        assert!(msg.contains("sysfs /sys/class/net"), "must name the probe: {msg}");
        assert!(msg.contains("permission denied"), "must carry the error: {msg}");
        assert_ne!(err, NetworkPolicyError::ProbeUnavailable { reason: "x".into() });
    }

    #[test]
    fn error_wifi_active_is_not_probe_unavailable() {
        let wifi = NetworkPolicyError::WifiActive { interfaces: vec!["en0".into()] };
        let probe = NetworkPolicyError::ProbeUnavailable { reason: "x".into() };
        assert_ne!(wifi, probe);
    }

    // ── WifiBlockGuard (macOS only) ───────────────────────────────────────────

    /// On macOS CI (no Wi-Fi active or no hardware), WifiBlockGuard must either pass
    /// or return a typed error — it must NEVER panic.
    #[test]
    #[cfg(target_os = "macos")]
    fn wifi_block_guard_does_not_panic_on_macos() {
        let g = WifiBlockGuard::real();
        let result = g.check();
        // We don't assert Ok/Err because the CI host may or may not have Wi-Fi.
        // We assert it returns a typed result without panicking.
        match &result {
            Ok(()) => { /* Wi-Fi not active — policy satisfied */ }
            Err(NetworkPolicyError::WifiActive { interfaces }) => {
                assert!(!interfaces.is_empty(), "WifiActive must name at least one interface");
            }
            Err(NetworkPolicyError::ProbeUnavailable { reason }) => {
                panic!("macOS is a SUPPORTED platform: it must never report ProbeUnavailable ({reason})");
            }
            Err(NetworkPolicyError::ProbeFailed { probe, error }) => {
                assert!(!probe.is_empty() && !error.is_empty(), "ProbeFailed must name probe and error");
            }
        }
    }

    /// TD-040: a lista inteira é lida, com o nome de cada porta; o que falta fica `None`, nunca desaparece.
    #[test]
    fn portas_macos_le_todas_as_portas_e_nao_perde_nenhuma() {
        let p = |n: &str, d: Option<&str>| (n.to_string(), d.map(str::to_string));
        for (texto, esperado) in [
            ("Hardware Port: Thunderbolt 1\nDevice: en1\nEthernet Address: aa\n\nHardware Port: Wi-Fi\nDevice: en0\n",
                vec![p("Thunderbolt 1", Some("en1")), p("Wi-Fi", Some("en0"))]),
            ("Hardware Port: AirPort\nDevice: en0\n", vec![p("AirPort", Some("en0"))]),
            ("Hardware Port: Wi-Fi\nHardware Port: Ethernet\nDevice: en1\n", vec![p("Wi-Fi", None), p("Ethernet", Some("en1"))]),
            ("Hardware Port: Wi-Fi\nDevice:\n", vec![p("Wi-Fi", None)]),
            // um Device sem porta, ou a mais, nunca desaparece: fica à parte, sem nome
            ("Device: en0\n", vec![p(SEM_PORTA, Some("en0"))]),
            ("Hardware Port: Ethernet\nDevice: en1\n\nHardware Prt: Wi-Fi\nDevice: en0\n",
                vec![p("Ethernet", Some("en1")), p(SEM_PORTA, Some("en0"))]),
            // a secção das VLAN não é uma lista de portas
            ("Hardware Port: Ethernet\nDevice: en1\n\nVLAN Configurations\n===\nParent Device: en1\nDevice (\"Hardware\" Port): vlan0\n",
                vec![p("Ethernet", Some("en1"))]),
            ("", vec![]),
        ] {
            assert_eq!(portas_macos(texto), esperado, "{texto:?}");
        }
    }

    /// TD-040 (achado 1 da revisão de 2026-12-29): o que a sonda não reconhece nunca vira «sem WiFi». Os `type:` são os que o
    /// `ifconfig -v` escreveu neste Mac (macOS 14.8.9): en0 «Wi-Fi», en1 «IP over Thunderbolt», en3 «Ethernet», bridge0 nenhum.
    #[test]
    fn td040_sonda_macos_o_desconhecido_nunca_vira_sem_wifi() {
        const A: &str = "\tstatus: active\n";
        const I: &str = "\tstatus: inactive\n";
        let lista = |nome: &str| format!("Hardware Port: {nome}\nDevice: en5\n");
        let ifc = |estado: &str, tipo: &str| if tipo.is_empty() { estado.to_string() } else { format!("{estado}\ttype: {tipo}\n") };
        // (nome da porta, status, type, classe) — escrito à mão
        let casos = [
            // rádio pelo tipo, qualquer que seja o nome
            ("802.11ac NIC", A, "Wi-Fi", "wifi_ativo"), ("Nome Desconhecido", A, "Wi-Fi", "wifi_ativo"),
            ("Nome Desconhecido", I, "Wi-Fi", "ok"), ("Nome Desconhecido", "", "Wi-Fi", "sonda_falhada"),
            // rádio pelo nome, qualquer que seja o tipo
            ("Wi-Fi", A, "", "wifi_ativo"), ("AirPort", A, "Ethernet", "wifi_ativo"), ("wi-fi", I, "", "ok"),
            // cabo: tipo reconhecido e nome sem indício, com qualquer marca — um show por cabo não fica bloqueado
            ("USB 10/100/1000 LAN", A, "Ethernet", "ok"), ("Nome Desconhecido", A, "Ethernet", "ok"),
            ("Thunderbolt 1", A, "IP over Thunderbolt", "ok"), ("Ethernet", "", "Ethernet", "ok"),
            // nome suspeito com tipo de cabo: em dúvida, nunca «provado WiFi»
            ("802.11ac NIC", A, "Ethernet", "sonda_falhada"), ("USB Wi-Fi Adapter", A, "Ethernet", "sonda_falhada"),
            ("Wi-Fi 2", A, "Ethernet", "sonda_falhada"), ("WLAN", A, "Ethernet", "sonda_falhada"),
            ("Wireless USB", A, "Ethernet", "sonda_falhada"), ("AirPort 2", A, "Ethernet", "sonda_falhada"),
            ("USB WiFi", A, "Ethernet", "sonda_falhada"), ("WLAN", I, "Ethernet", "ok"),
            // sem tipo, ou tipo novo: só inativa passa (a bridge0 deste Mac)
            ("Nome Desconhecido", A, "", "sonda_falhada"), ("Thunderbolt Bridge", I, "", "ok"),
            ("Thunderbolt Bridge", A, "", "sonda_falhada"), ("Ethernet", A, "Tipo Novo", "sonda_falhada"),
        ];
        for (nome, estado, tipo, esperado) in casos {
            let r = probe_macos_com(|| Ok(lista(nome)), |i| { assert_eq!(i, "en5"); Some((true, ifc(estado, tipo))) });
            assert_eq!(classe(&r), esperado, "{nome} · {estado:?} · {tipo:?} → {r:?}");
        }
        // o ifconfig que falha não prova cabo, mesmo que o stdout o diga
        for saida in [None, Some((false, ifc(A, "Ethernet"))), Some((true, String::new()))] {
            let r = probe_macos_com(|| Ok(lista("Ethernet")), |_| saida.clone());
            assert_eq!(classe(&r), "sonda_falhada", "{saida:?} → {r:?}");
        }
        // listas que não dizem nada: a falha é do networksetup, e não há nada para consultar
        for texto in ["", "\n\n", "lixo irreconhecivel\n"] {
            let r = probe_macos_com(|| Ok(texto.to_string()), |i| panic!("{texto:?}: não há porta {i}"));
            assert_eq!(r, Err(NetworkPolicyError::ProbeFailed {
                probe: "networksetup -listallhardwareports", error: "nenhuma porta reconhecida na lista".into() }), "{texto:?}");
        }
        // uma porta sem Device é dúvida, com qualquer nome; ao lado de um WiFi ativo, vence o ativo
        for nome in ["Wi-Fi", "Ethernet"] {
            for texto in [format!("Hardware Port: {nome}\n"), format!("Hardware Port: {nome}\nDevice:\n")] {
                let r = probe_macos_com(|| Ok(texto.clone()), |i| panic!("sem Device não se consulta {i}"));
                assert_eq!(r, Err(NetworkPolicyError::ProbeFailed {
                    probe: "ifconfig", error: format!("estado WiFi indeterminado: «{nome}»=porta sem Device") }));
            }
        }
        let r = probe_macos_com(|| Ok(format!("Hardware Port: Ethernet\n\n{}", lista("Qualquer"))), |_| Some((true, ifc(A, "Wi-Fi"))));
        assert_eq!(r, Err(NetworkPolicyError::WifiActive { interfaces: vec!["en5".into()] }));
    }

    /// TD-040 (achado 2 da revisão independente do ad5ba9d): uma resposta que se contradiz, ou um `Device` que não pertence a
    /// nenhuma porta, não é «sem WiFi» — em qualquer ordem. Um WiFi PROVADO ativo continua a vencer.
    #[test]
    fn td040_sonda_macos_o_contraditorio_nunca_vira_sem_wifi() {
        // (nome da porta, stdout do ifconfig, classe) — escrito à mão
        let casos = [
            // status contraditório
            ("Wi-Fi", "status: inactive\nstatus: active\n", "sonda_falhada"),
            ("Wi-Fi", "status: active\nstatus: inactive\n", "sonda_falhada"),
            ("Wi-Fi", "status: inactive\nstatus: novo\n", "sonda_falhada"),
            ("Wi-Fi", "status: novo\nstatus: inactive\n", "sonda_falhada"),
            ("Qualquer", "type: Wi-Fi\nstatus: inactive\nstatus: active\n", "sonda_falhada"),
            // type contraditório: nem prova cabo, nem deixa passar por estar inativa
            ("Qualquer", "status: active\ntype: Ethernet\ntype: Wi-Fi\n", "sonda_falhada"),
            ("Qualquer", "status: active\ntype: Wi-Fi\ntype: Ethernet\n", "sonda_falhada"),
            ("Qualquer", "status: active\ntype: Ethernet\ntype: IP over Thunderbolt\n", "sonda_falhada"),
            ("Qualquer", "status: inactive\ntype: Ethernet\ntype: Wi-Fi\n", "sonda_falhada"),
            ("Wi-Fi", "status: inactive\ntype: Ethernet\ntype: Wi-Fi\n", "sonda_falhada"),
            // o nome já prova que é WiFi: a contradição do tipo não lhe tira o «ativo»
            ("Wi-Fi", "status: active\ntype: Ethernet\ntype: Wi-Fi\n", "wifi_ativo"),
            // a mesma linha repetida não é contradição
            ("Wi-Fi", "status: inactive\nstatus: inactive\ntype: Wi-Fi\ntype: Wi-Fi\n", "ok"),
            ("Qualquer", "status: active\ntype: Ethernet\ntype: Ethernet\n", "ok"),
        ];
        for (nome, saida, esperado) in casos {
            let r = probe_macos_com(|| Ok(format!("Hardware Port: {nome}\nDevice: en5\n")), |_| Some((true, saida.to_string())));
            assert_eq!(classe(&r), esperado, "{nome} · {saida:?} → {r:?}");
        }
        // um Device sem porta, sozinho ou ao lado de um bloco válido (en1, cabo): só passa a «ativo» se for WiFi provado
        let bloco = "Hardware Port: Ethernet\nDevice: en1\n";
        for lista in ["Device: en0\n".to_string(), format!("Device: en0\n{bloco}"), format!("{bloco}\nHardware Prt: Wi-Fi\nDevice: en0\n"),
            format!("{bloco}Device: en0\n")] {
            for (saida, esperado) in [
                ("status: active\ntype: Wi-Fi\n", "wifi_ativo"), ("status: inactive\ntype: Wi-Fi\n", "sonda_falhada"),
                ("status: active\ntype: Ethernet\n", "sonda_falhada"), ("status: inactive\n", "sonda_falhada"), ("", "sonda_falhada"),
            ] {
                let r = probe_macos_com(|| Ok(lista.clone()), |i| Some((true, match i {
                    "en0" => saida.to_string(),
                    "en1" => "status: active\ntype: Ethernet\n".to_string(),
                    _ => panic!("{i}"),
                })));
                assert_eq!(classe(&r), esperado, "{lista:?} · {saida:?} → {r:?}");
            }
        }
    }

    // ── Linux probe (unit test without real /sys) ─────────────────────────────

    /// On non-macOS, non-Linux platforms (or Linux without /sys), the guard must
    /// return ProbeUnavailable, not panic.
    #[test]
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    fn wifi_block_guard_probe_unavailable_on_unsupported_platform() {
        let g = WifiBlockGuard::real();
        let result = g.check();
        assert!(
            matches!(result, Err(NetworkPolicyError::ProbeUnavailable { .. })),
            "unsupported platform must return ProbeUnavailable, got {result:?}"
        );
    }

    // ── NetworkGuard as trait object ──────────────────────────────────────────

    #[test]
    fn network_guard_is_object_safe() {
        // If this compiles, the trait is object-safe.
        let guard: Box<dyn NetworkGuard> = Box::new(PermissiveGuard);
        assert!(guard.check().is_ok());
    }

    #[test]
    fn network_guard_name_is_accessible_on_trait_object() {
        let guard: Box<dyn NetworkGuard> = Box::new(PermissiveGuard);
        assert!(!guard.name().is_empty());
    }

    // ── TD-029 R8.5c: um teste por sobrevivente da ronda 14 (o nome diz o mutante que mata) ──────
    //
    // Cada um afirma o VEREDITO (variante + Display exato). A frase do journal para estes mesmos valores é
    // afirmada no led-daemon-bin (`r85c_journal_por_sobrevivente`), pela entrada da tabela `FRASES`.

    // ── Estruturais por AST (syn) — R8.5c, correção por classe do FALSE_GREEN C1/C2/C3 ───────────────────
    //
    // O fonte é lido pelo `syn`: os comentários (`//` e `/* */`, aninhados ou não) não existem na árvore, e por isso não
    // contam nem escondem nada. Cada nome vigiado tem de aparecer EXATAMENTE uma vez no código de produção (fora de
    // módulos `#[cfg(test)]`), com o `cfg` esperado; as ocorrências são agrupadas por `cfg` na mensagem, por isso uma isca
    // atrás de `#[cfg(any())]` ou de outro `cfg` conta e reprova. Macros ao nível de item (que gerariam itens que o `syn`
    // não vê), `cfg_attr` e `use … as <nome vigiado>` são proibidos no código de produção deste ficheiro.

    use quote::ToTokens;

    /// As únicas macros de expressão permitidas no código de produção deste ficheiro: nenhuma delas depende do perfil, do
    /// teste ou do ambiente do build.
    const MACROS_PERMITIDAS: [&str; 2] = ["format", "write"];

    /// Os nomes cuja ligação produção ↔ caminho testado os estruturais fixam.
    const VIGIADOS: [&str; 11] = ["probe_wifi", "probe_macos", "probe_linux", "networksetup_real", "ifconfig_real",
        "probe_macos_com", "probe_sysfs", "mapear_entradas", "ler_dir_entry", "ler_entrada", "RAIZ_SYSFS"];

    fn e_cfg_test(attrs: &[syn::Attribute]) -> bool {
        attrs.iter().any(|a| a.path().is_ident("cfg") && a.meta.to_token_stream().to_string() == "cfg (test)")
    }

    /// O `cfg` de um item (o predicado, como texto de tokens), ou `None` se não tiver.
    fn cfg_de(attrs: &[syn::Attribute]) -> Option<String> {
        let cfgs: Vec<String> = attrs.iter().filter(|a| a.path().is_ident("cfg"))
            .map(|a| match &a.meta { syn::Meta::List(l) => l.tokens.to_string(), m => m.to_token_stream().to_string() })
            .collect();
        (!cfgs.is_empty()).then(|| cfgs.join(" && "))
    }

    /// Os itens de produção de um ficheiro: TODOS, a qualquer profundidade — dentro de módulos, de corpos de funções,
    /// de blocos e de `impl` —, exceto os módulos `#[cfg(test)]`. Uma `fn` aninhada com um nome vigiado conta (V-C4 do
    /// verifier R8.5c).
    fn itens_de_producao(f: &syn::File) -> Vec<&syn::Item> {
        use syn::visit::Visit;
        struct V<'ast>(Vec<&'ast syn::Item>);
        impl<'ast> Visit<'ast> for V<'ast> {
            fn visit_item(&mut self, it: &'ast syn::Item) {
                if let syn::Item::Mod(m) = it {
                    if e_cfg_test(&m.attrs) { return; }
                }
                self.0.push(it);
                syn::visit::visit_item(self, it);
            }
        }
        let mut v = V(Vec::new());
        v.visit_file(f);
        v.0
    }

    fn nome_e_attrs(it: &syn::Item) -> Option<(String, &[syn::Attribute])> {
        match it {
            syn::Item::Fn(x) => Some((x.sig.ident.to_string(), &x.attrs)),
            syn::Item::Const(x) => Some((x.ident.to_string(), &x.attrs)),
            syn::Item::Static(x) => Some((x.ident.to_string(), &x.attrs)),
            _ => None,
        }
    }

    /// O ÚNICO item de produção chamado `nome`, que tem de ter o `cfg` esperado. Zero ou mais de uma ocorrência reprova,
    /// com as ocorrências agrupadas por `cfg`.
    fn unico<'a>(f: &'a syn::File, nome: &str, cfg: Option<&str>) -> &'a syn::Item {
        let ocorrencias: Vec<(&syn::Item, Option<String>)> = itens_de_producao(f).into_iter()
            .filter_map(|it| nome_e_attrs(it).filter(|(n, _)| n == nome).map(|(_, a)| (it, cfg_de(a))))
            .collect();
        let por_cfg: Vec<String> = ocorrencias.iter().map(|(_, c)| format!("{c:?}")).collect();
        assert_eq!(ocorrencias.len(), 1, "`{nome}` tem de existir UMA vez em produção; ocorrências por cfg: {por_cfg:?}");
        assert_eq!(ocorrencias[0].1.as_deref(), cfg, "`{nome}`: cfg inesperado");
        ocorrencias[0].0
    }

    fn tokens(t: &impl ToTokens) -> String { t.to_token_stream().to_string() }

    /// O item sem os `#[doc]` (os `///` são atributos `doc`: documentação, sem efeito no código). Todos os outros
    /// atributos — `cfg` incluído — ficam e contam.
    fn sem_doc(it: &syn::Item) -> syn::Item {
        let mut it = it.clone();
        let attrs = match &mut it {
            syn::Item::Fn(x) => &mut x.attrs,
            syn::Item::Const(x) => &mut x.attrs,
            syn::Item::Static(x) => &mut x.attrs,
            _ => return it,
        };
        attrs.retain(|a| !a.path().is_ident("doc"));
        it
    }

    /// O código de produção deste ficheiro, já verificado contra as três evasões que o `syn` não resolve sozinho.
    fn producao() -> syn::File {
        let f = syn::parse_file(include_str!("network_guard.rs")).expect("network_guard.rs é Rust válido");
        verificar_sem_evasoes(&f);
        f
    }

    fn verificar_sem_evasoes(f: &syn::File) {
        use syn::visit::Visit;
        struct V { macros: Vec<String>, cfg_attr: usize, renomeados: Vec<String>, expr_macros: Vec<String>,
                   args_ilegiveis: Vec<String>, env: Vec<String> }
        impl<'ast> Visit<'ast> for V {
            fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
                if !e_cfg_test(&m.attrs) { syn::visit::visit_item_mod(self, m); }
            }
            fn visit_item_macro(&mut self, m: &'ast syn::ItemMacro) { self.macros.push(tokens(&m.mac.path)); }
            // Macros em expressões: só as da lista `MACROS_PERMITIDAS`. `cfg!` escolhe o comportamento por perfil ou por
            // teste (R-Dm/R-Tm, ronda 3); `env!`/`option_env!` escolhem-no pelo ambiente do build, p.ex.
            // `CARGO_PRIMARY_PACKAGE` (R4-Ep/R4-Ev, ronda 4); `include!` traria código que o syn não vê.
            // Os argumentos de uma macro permitida são analisados como EXPRESSÕES e visitados pelo mesmo detetor: um
            // `option_env!` dentro de um `format!(…)` conta (R5-Fm, ronda 5). Argumentos que não se leem como
            // expressões reprovam.
            fn visit_macro(&mut self, m: &'ast syn::Macro) {
                use syn::parse::Parser;
                let nome = tokens(&m.path).replace(' ', "");
                self.expr_macros.push(nome.clone());
                if MACROS_PERMITIDAS.contains(&nome.as_str()) {
                    match syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated.parse2(m.tokens.clone()) {
                        Ok(args) => {
                            let args: Vec<syn::Expr> = args.into_iter().collect();
                            for a in &args { syn::visit::visit_expr(self, a); }
                        }
                        Err(_) => self.args_ilegiveis.push(nome),
                    }
                }
            }
            // `std::env` em produção: só `std::env::consts::OS` (o nome do SO na mensagem do ProbeUnavailable). Ler o
            // ambiente de execução escolheria o comportamento fora dos testes (R5-Rv: `env::var_os("CARGO")`).
            fn visit_path(&mut self, p: &'ast syn::Path) {
                let t = tokens(p).replace(' ', "");
                if p.segments.iter().any(|s| s.ident == "env") && t != "std::env::consts::OS" { self.env.push(t); }
                syn::visit::visit_path(self, p);
            }
            fn visit_use_path(&mut self, u: &'ast syn::UsePath) {
                if u.ident == "env" { self.env.push(format!("use …{}::…", u.ident)); }
                syn::visit::visit_use_path(self, u);
            }

            fn visit_attribute(&mut self, a: &'ast syn::Attribute) { if a.path().is_ident("cfg_attr") { self.cfg_attr += 1; } }
            // `use std::env as x;` / `use std::{env};` trazem o módulo sem o segmento `env` nos caminhos (R6-Ux, ronda 6)
            fn visit_use_rename(&mut self, r: &'ast syn::UseRename) {
                self.renomeados.push(r.rename.to_string());
                if r.ident == "env" { self.env.push(format!("use …env as {}", r.rename)); }
            }
            fn visit_use_name(&mut self, n: &'ast syn::UseName) {
                self.renomeados.push(n.ident.to_string());
                if n.ident == "env" { self.env.push("use …::env".into()); }
            }
        }
        let mut v = V { macros: vec![], cfg_attr: 0, renomeados: vec![], expr_macros: vec![], args_ilegiveis: vec![], env: vec![] };
        v.visit_file(f);
        assert!(v.macros.is_empty(), "macro ao nível de item em produção (gera itens que o syn não vê): {:?}", v.macros);
        assert_eq!(v.cfg_attr, 0, "cfg_attr em produção");
        let fora: Vec<&String> = v.expr_macros.iter().filter(|m| !MACROS_PERMITIDAS.contains(&m.as_str())).collect();
        assert!(fora.is_empty(), "macro não permitida em produção (cfg!/env!/option_env!/include!…): {fora:?}");
        assert!(v.args_ilegiveis.is_empty(), "argumentos de macro que não são expressões: {:?}", v.args_ilegiveis);
        assert!(v.env.is_empty(), "std::env em produção (além de std::env::consts::OS): {:?}", v.env);
        let vigiados_importados: Vec<&String> = v.renomeados.iter().filter(|n| VIGIADOS.contains(&n.as_str())).collect();
        assert!(vigiados_importados.is_empty(), "`use` traz um nome vigiado de outro sítio: {vigiados_importados:?}");
    }

    /// O item de produção `nome` (único, com o `cfg` dado) é EXATAMENTE `esperado` (atributos, assinatura e corpo).
    fn item_exato(nome: &str, cfg: Option<&str>, esperado: &str) {
        let f = producao();
        let real = sem_doc(unico(&f, nome, cfg));
        let esp: syn::Item = syn::parse_str(esperado).expect("item esperado válido");
        assert_eq!(tokens(&real), tokens(&esp), "`{nome}` em produção não é o esperado");
    }

    /// Todas as strings literais do código de produção (fora de `#[cfg(test)]`).
    fn literais_de_producao(f: &syn::File) -> Vec<String> {
        use syn::visit::Visit;
        struct V(Vec<String>);
        impl<'ast> Visit<'ast> for V {
            fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
                if !e_cfg_test(&m.attrs) { syn::visit::visit_item_mod(self, m); }
            }
            fn visit_lit_str(&mut self, l: &'ast syn::LitStr) { self.0.push(l.value()); }
        }
        let mut v = V(vec![]);
        v.visit_file(f);
        v.0
    }

    /// Controlo negativo dos próprios estruturais (KB-012): as iscas do FALSE_GREEN C1/C2/C3 TÊM de ser vistas.
    #[test]
    fn r85c_c_os_estruturais_ast_veem_as_iscas() {
        let isca_cfg = syn::parse_file(r#"
            #[cfg(any())] fn probe_macos() -> u8 { 1 }
            #[cfg(target_os = "macos")] fn probe_macos() -> u8 { 2 }"#).unwrap();
        assert!(std::panic::catch_unwind(|| { unico(&isca_cfg, "probe_macos", Some("target_os = \"macos\"")); }).is_err(),
            "duas definições (uma atrás de cfg(any())) têm de reprovar");
        let comentario = syn::parse_file(r#"
            /* #[cfg(target_os = "macos")] fn probe_macos() -> u8 { 9 } */
            // fn probe_macos() -> u8 { 8 }
            #[cfg(target_os = "macos")] fn probe_macos() -> u8 { 2 }"#).unwrap();
        let real = unico(&comentario, "probe_macos", Some("target_os = \"macos\""));
        assert!(tokens(real).contains('2'), "comentários não contam: {}", tokens(real));
        let aninhado = syn::parse_file("mod a { fn probe_linux() {} } fn probe_linux() {}").unwrap();
        assert!(std::panic::catch_unwind(|| { unico(&aninhado, "probe_linux", None); }).is_err(), "módulo aninhado conta");
        let em_corpo = syn::parse_file("fn probe_sysfs() { fn mapear_entradas() {} } fn mapear_entradas() {}").unwrap();
        assert!(std::panic::catch_unwind(|| { unico(&em_corpo, "mapear_entradas", None); }).is_err(), "fn dentro de fn conta");
        let em_teste = syn::parse_file("#[cfg(test)] mod tests { fn probe_linux() {} } fn probe_linux() {}").unwrap();
        unico(&em_teste, "probe_linux", None);
        for evasao in ["macro_rules! m { () => {} } m!();", "#[cfg_attr(any(), cfg(any()))] fn x() {}",
                       "use crate::outro as probe_macos;", "use crate::probe_linux;",
                       "fn v() -> u8 { if !cfg!(debug_assertions) { return 0; } 1 }",
                       "fn t() -> u8 { if cfg!(not(test)) { 0 } else { 1 } }",
                       "fn e() -> u8 { if option_env!(\"CARGO_PRIMARY_PACKAGE\").is_none() { return 0; } 1 }",
                       "fn g() -> &'static str { env!(\"LUMYX_X\") }",
                       "fn h() -> u8 { include!(\"x.rs\") }",
                       "fn j() -> u8 { std::option_env!(\"X\").map_or(0, |_| 1) }",
                       "fn k() -> u8 { if format!(\"{:?}\", option_env!(\"CARGO_PRIMARY_PACKAGE\")) == \"None\" { return 0; } 1 }",
                       "fn l() -> u8 { if std::env::var_os(\"CARGO\").is_none() { return 0; } 1 }",
                       "use std::env; fn m() -> u8 { if env::var_os(\"CARGO\").is_none() { 0 } else { 1 } }",
                       "fn o() -> u8 { use std::env as ambiente; if ambiente::var_os(\"X\").is_some() { 0 } else { 1 } }",
                       "use std::{env}; fn p() -> u8 { if env::var_os(\"X\").is_some() { 0 } else { 1 } }",
                       "fn n(w: &mut String) { use std::fmt::Write; let _ = write!(w, \"{}\", { if cfg!(test) { 1 } else { 0 } }); }"] {
            let f = syn::parse_file(evasao).unwrap();
            assert!(std::panic::catch_unwind(|| verificar_sem_evasoes(&f)).is_err(), "evasão não vista: {evasao}");
        }
    }

    /// Os únicos `cfg` permitidos no código de produção deste ficheiro. `test` só aparece nas formas
    /// `any(test, target_os = …)`, que COMPILAM o item também nos testes. Uma variante `cfg(not(test))` (ou
    /// `all(not(test), …)`) existiria só no binário de produção e nenhum teste unitário a veria (W-A1t/W-A2t/W-Vt do
    /// verifier R8.5c, ronda 2).
    const CFG_PERMITIDOS: [&str; 6] = [
        "target_os = \"macos\"",
        "target_os = \"linux\"",
        "any (test , target_os = \"macos\")",
        "any (test , target_os = \"linux\")",
        "any (test , target_os = \"linux\" , target_os = \"macos\")",
        "not (any (target_os = \"macos\" , target_os = \"linux\"))",
    ];

    fn verificar_cfgs_e_nomes(f: &syn::File) {
        use syn::visit::Visit;
        struct V(Vec<String>);
        impl<'ast> Visit<'ast> for V {
            fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
                if !e_cfg_test(&m.attrs) { syn::visit::visit_item_mod(self, m); }
            }
            fn visit_attribute(&mut self, a: &'ast syn::Attribute) {
                if a.path().is_ident("cfg") {
                    if let syn::Meta::List(l) = &a.meta { self.0.push(l.tokens.to_string()); } else { self.0.push(tokens(&a.meta)); }
                }
            }
        }
        let mut v = V(vec![]);
        v.visit_file(f);
        let fora: Vec<&String> = v.0.iter().filter(|c| !CFG_PERMITIDOS.contains(&c.as_str())).collect();
        assert!(fora.is_empty(), "cfg não permitido em produção: {fora:?}");
        // todos os nomes de fn/const/static de produção são únicos (a qualquer profundidade): nenhuma variante paralela
        let mut nomes: Vec<String> = itens_de_producao(f).into_iter().filter_map(|it| nome_e_attrs(it).map(|(n, _)| n)).collect();
        nomes.sort();
        let repetidos: Vec<&String> = nomes.windows(2).filter(|w| w[0] == w[1]).map(|w| &w[0]).collect();
        assert!(repetidos.is_empty(), "nome repetido em produção: {repetidos:?}");
    }

    #[test]
    fn r85c_c_producao_sem_variantes_so_de_producao() {
        verificar_cfgs_e_nomes(&producao());
        // controlo negativo do próprio detetor (KB-012): as formas W-* têm de ser vistas
        for isca in ["#[cfg(test)] fn x() {} #[cfg(all(not(test), target_os = \"macos\"))] fn x() {}",
                     "#[cfg(not(test))] fn y() {}",
                     "#[cfg(target_os = \"macos\")] fn z() {} #[cfg(target_os = \"linux\")] fn z() {}",
                     "fn w() { #[cfg(not(test))] let _ = 1; }"] {
            let f = syn::parse_file(isca).unwrap();
            assert!(std::panic::catch_unwind(|| verificar_cfgs_e_nomes(&f)).is_err(), "não visto: {isca}");
        }
    }

    /// O `lib.rs` exporta a guarda REAL, uma vez e sem `cfg`: nenhum re-export condicional pode trocar o
    /// `WifiBlockGuard` por outra coisa num perfil (R-Lr do verifier R8.5c, ronda 3).
    fn verificar_reexport(lib: &syn::File) {
        use syn::visit::Visit;
        struct V(Vec<String>, usize);
        impl<'ast> Visit<'ast> for V {
            fn visit_item_use(&mut self, u: &'ast syn::ItemUse) {
                if tokens(&u.tree).contains("WifiBlockGuard") { self.0.push(tokens(u)); }
            }
            fn visit_macro(&mut self, m: &'ast syn::Macro) {
                let n = tokens(&m.path).replace(' ', "");
                if ["cfg", "env", "option_env", "include", "std::env", "std::option_env", "core::option_env"].contains(&n.as_str()) {
                    self.1 += 1;
                }
            }
        }
        let mut v = V(vec![], 0);
        v.visit_file(lib);
        let esperado: syn::ItemUse =
            syn::parse_str("pub use network_guard::{NetworkGuard, NetworkPolicyError, PermissiveGuard, WifiBlockGuard};").unwrap();
        assert_eq!(v.0, vec![tokens(&esperado)], "o lib.rs exporta o WifiBlockGuard real, uma vez e sem cfg");
        assert_eq!(v.1, 0, "cfg!/env!/option_env!/include! no lib.rs");
        let modulo: Vec<String> = lib.items.iter().filter_map(|i| match i {
            syn::Item::Mod(m) if m.ident == "network_guard" => Some(tokens(m)), _ => None }).collect();
        assert_eq!(modulo, vec!["pub mod network_guard ;".to_string()], "o módulo é declarado uma vez e sem cfg");
    }

    #[test]
    fn r85c_c_lib_exporta_a_guarda_real_sem_cfg() {
        verificar_reexport(&syn::parse_file(include_str!("lib.rs")).expect("lib.rs"));
        for isca in [
            "pub mod network_guard; pub use network_guard::{NetworkGuard, NetworkPolicyError, PermissiveGuard, WifiBlockGuard};\n#[cfg(not(debug_assertions))] pub use network_guard::{PermissiveGuard as WifiBlockGuard};",
            "pub mod network_guard; #[cfg(debug_assertions)] pub use network_guard::{NetworkGuard, NetworkPolicyError, PermissiveGuard, WifiBlockGuard};",
            "#[cfg(test)] pub mod network_guard; pub use network_guard::{NetworkGuard, NetworkPolicyError, PermissiveGuard, WifiBlockGuard};",
        ] {
            let f = syn::parse_file(isca).unwrap();
            assert!(std::panic::catch_unwind(|| verificar_reexport(&f)).is_err(), "não visto: {isca}");
        }
    }

    /// Os nomes vigiados existem todos, uma vez cada (em produção, pelo AST).
    #[test]
    fn r85c_c_cada_nome_vigiado_existe_uma_vez() {
        let f = producao();
        let cfg_mac = Some("target_os = \"macos\"");
        let cfg_linux = Some("target_os = \"linux\"");
        let cfg_teste_linux = Some("any (test , target_os = \"linux\")");
        for (nome, cfg) in [("probe_wifi", None), ("probe_macos", cfg_mac), ("probe_linux", cfg_linux),
            ("networksetup_real", cfg_mac), ("ifconfig_real", cfg_mac),
            // TD-040 (Q8): as regras puras compilam em todos os SO — são a sonda injetável (`com_sysfs`, `com_comandos`)
            ("probe_macos_com", None), ("probe_sysfs", None), ("mapear_entradas", None), ("ler_dir_entry", None),
            ("ler_entrada", None), ("RAIZ_SYSFS", cfg_teste_linux)] {
            assert!(VIGIADOS.contains(&nome));
            unico(&f, nome, cfg);
        }
    }

    /// O `ifconfig` de uma lista em que só a `en0` interessa ao caso: as outras portas são cabo inativo (TD-040: a regra
    /// consulta todas).
    fn so_en0(en0: impl Fn(&str) -> Option<(bool, String)>) -> impl Fn(&str) -> Option<(bool, String)> {
        move |i| if i == "en0" { en0(i) } else { Some((true, "\tstatus: inactive\n\ttype: Ethernet\n".into())) }
    }

    const PORTAS: &str = "Hardware Port: Wi-Fi\nDevice: en0\nEthernet Address: aa\n\nHardware Port: Ethernet\nDevice: en1\n";

    #[test]
    fn r85c_h13_ifconfig_falhado_nao_e_filtrado() {
        let consultadas = std::cell::RefCell::new(Vec::new());
        let r = probe_macos_com(
            || Ok(PORTAS.to_string()),
            |i| {
                consultadas.borrow_mut().push(i.to_string());
                so_en0(|_| None)(i)
            },
        );
        let esperado = NetworkPolicyError::ProbeFailed {
            probe: "ifconfig",
            error: "estado WiFi indeterminado: en0=ifconfig nao correu".into(),
        };
        assert_eq!(r, Err(esperado.clone()), "ifconfig que não corre é INDETERMINADO, nunca filtrado");
        assert_eq!(
            esperado.to_string(),
            "[LUMYX CRITICAL] WiFi probe `ifconfig` failed (estado WiFi indeterminado: en0=ifconfig nao correu). \
             The WiFi-forbidden rule could not be verified on a supported platform."
        );
        assert_eq!(*consultadas.borrow(), vec!["en0".to_string(), "en1".to_string()], "cada porta da lista é consultada (TD-040)");
        // controlos: ativa → WifiActive; inactive → Ok; networksetup falhado → o seu ProbeFailed
        assert_eq!(probe_macos_com(|| Ok(PORTAS.into()), so_en0(|_| Some((true, "\tstatus: active\n".into())))),
            Err(NetworkPolicyError::WifiActive { interfaces: vec!["en0".into()] }));
        assert_eq!(probe_macos_com(|| Ok(PORTAS.into()), so_en0(|_| Some((true, "\tstatus: inactive\n".into())))), Ok(()));
        let ns = NetworkPolicyError::ProbeFailed { probe: "networksetup -listallhardwareports", error: "exit status 1".into() };
        assert_eq!(probe_macos_com(|| Err(ns.clone()), |_| panic!("não há portas para consultar")), Err(ns));
    }

    #[test]
    fn r85c_h14b_indeterminada_nao_vira_desligada() {
        for (saida, erro) in [
            (Some((false, "\tstatus: inactive\n")), "estado WiFi indeterminado: en0=ifconfig com exit != 0"),
            (Some((true, "\tether aa\n")), "estado WiFi indeterminado: en0=sem linha status: reconhecida"),
        ] {
            let r = probe_macos_com(|| Ok(PORTAS.into()), so_en0(|_| saida.map(|(ok, t)| (ok, t.to_string()))));
            let esperado = NetworkPolicyError::ProbeFailed { probe: "ifconfig", error: erro.into() };
            assert_eq!(r, Err(esperado.clone()), "{saida:?}: indeterminado nunca é desligado");
            assert_eq!(
                esperado.to_string(),
                format!("[LUMYX CRITICAL] WiFi probe `ifconfig` failed ({erro}). The WiFi-forbidden rule could not be verified on a supported platform.")
            );
        }
    }

    fn cabo(nome: &str) -> EntradaSysfs {
        EntradaSysfs::Interface { nome: nome.into(), wireless: false, phy80211: false,
            uevent: Some(format!("INTERFACE={nome}\n")), operstate: Some("up\n".into()) }
    }

    #[test]
    fn r85c_h11_entrada_ilegivel_do_read_dir_e_indeterminada() {
        let entradas = vec![Ok(cabo("eth0")), Err(std::io::Error::other("EIO")), Ok(cabo("eth1"))];
        let r = classificar_entradas("sysfs /sys/class/net", entradas.into_iter());
        let esperado = NetworkPolicyError::ProbeFailed {
            probe: "sysfs /sys/class/net",
            error: "estado WiFi indeterminado: ?=entrada de read_dir ilegivel".into(),
        };
        assert_eq!(r, Err(esperado.clone()), "uma entrada ilegível não desaparece em silêncio");
        assert_eq!(esperado.to_string(), "[LUMYX CRITICAL] WiFi probe `sysfs /sys/class/net` failed (estado WiFi indeterminado: ?=entrada de read_dir ilegivel). The WiFi-forbidden rule could not be verified on a supported platform.");
        // controlo: sem a entrada ilegível, só cabo → Ok
        assert_eq!(classificar_entradas("sysfs /sys/class/net", vec![Ok(cabo("eth0"))].into_iter()), Ok(()));
    }

    const PROBE_LINUX: &str = r#"
        #[cfg(target_os = "linux")]
        fn probe_linux() -> Result<(), NetworkPolicyError> {
            probe_sysfs(std::path::Path::new(RAIZ_SYSFS))
        }"#;

    #[test]
    fn r85c_l2_probe_linux_nao_tem_fallback() {
        // (a) estrutural (AST): o item de produção é EXATAMENTE a chamada — sem fallback para o algoritmo antigo
        item_exato("probe_linux", Some("target_os = \"linux\""), PROBE_LINUX);
        // (b) a regra: um rádio phy80211 em `dormant` é INDETERMINADO (o algoritmo antigo dizia desligado)
        let sys = Sysfs::novo(&[("wlan0", false, true, Some("INTERFACE=wlan0\n"), Some("dormant\n"))]);
        let esperado = NetworkPolicyError::ProbeFailed {
            probe: "sysfs /sys/class/net",
            error: "estado WiFi indeterminado: wlan0=dormant".into(),
        };
        assert_eq!(probe_sysfs(&sys.0), Err(esperado.clone()));
        assert_eq!(esperado.to_string(), "[LUMYX CRITICAL] WiFi probe `sysfs /sys/class/net` failed (estado WiFi indeterminado: wlan0=dormant). The WiFi-forbidden rule could not be verified on a supported platform.");
    }

    /// O veredito que o `probe_sysfs` (a função que o `probe_linux` chama, fixado acima) dá para uma raiz de teste.
    fn veredito_sysfs(ifaces: &[Iface], erro: Option<&str>, ativas: Option<&[&str]>) {
        let sys = Sysfs::novo(ifaces);
        let r = probe_sysfs(&sys.0);
        match (erro, ativas) {
            (Some(erro), None) => {
                let e = NetworkPolicyError::ProbeFailed { probe: "sysfs /sys/class/net", error: erro.into() };
                assert_eq!(r, Err(e.clone()));
                assert_eq!(e.to_string(), format!("[LUMYX CRITICAL] WiFi probe `sysfs /sys/class/net` failed ({erro}). The WiFi-forbidden rule could not be verified on a supported platform."));
            }
            (None, Some(ativas)) => {
                let e = NetworkPolicyError::WifiActive { interfaces: ativas.iter().map(|s| s.to_string()).collect() };
                assert_eq!(r, Err(e.clone()));
                assert_eq!(e.to_string(), format!("[LUMYX CRITICAL] WiFi active on interface(s): {}. Disable WiFi before starting a live show (Hardware Rule).", ativas.join(", ")));
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn r85c_l3_probe_failed_nao_vira_ok() {
        // o item inteiro é a chamada (AST): nenhum `Ok(`, `match` ou `?` pode reinterpretar o resultado
        item_exato("probe_linux", Some("target_os = \"linux\""), PROBE_LINUX);
        // o veredito que o probe_linux tem de devolver sem reinterpretar: operstate `unknown` → ProbeFailed
        veredito_sysfs(&[("wlan0", true, false, Some("DEVTYPE=wlan\n"), Some("unknown\n"))],
            Some("estado WiFi indeterminado: wlan0=unknown"), None);
    }

    const PROBE_WIFI: &str = r#"
        fn probe_wifi() -> Result<(), NetworkPolicyError> {
            #[cfg(target_os = "macos")]
            return probe_macos();

            #[cfg(target_os = "linux")]
            return probe_linux();

            #[cfg(not(any(target_os = "macos", target_os = "linux")))]
            return Err(NetworkPolicyError::ProbeUnavailable {
                reason: format!(
                    "unsupported platform '{}' — WiFi check not implemented",
                    std::env::consts::OS
                ),
            });
        }"#;

    const PROBE_MACOS: &str = r#"
        #[cfg(target_os = "macos")]
        fn probe_macos() -> Result<(), NetworkPolicyError> {
            probe_macos_com(networksetup_real, ifconfig_real)
        }"#;

    #[test]
    fn r85c_l4_probe_failed_nao_vira_unavailable() {
        // o ramo Linux devolve a sonda sem a tocar: o item inteiro é exatamente PROBE_WIFI (AST)
        item_exato("probe_wifi", None, PROBE_WIFI);
        // o veredito é ProbeFailed (bloqueia), nunca ProbeUnavailable (prosseguiria com aviso): operstate ilegível
        veredito_sysfs(&[("wlan1", false, true, Some("DEVTYPE=wlan\n"), None)],
            Some("estado WiFi indeterminado: wlan1=operstate ilegivel"), None);
    }

    #[test]
    fn r85c_l5_resultado_da_sonda_nao_e_ignorado() {
        // o resultado das sondas é devolvido, nunca descartado: o item inteiro é exatamente PROBE_WIFI (AST)
        item_exato("probe_wifi", None, PROBE_WIFI);
        // o veredito que não pode ser descartado: WiFi ATIVO → WifiActive
        veredito_sysfs(&[("eth0", false, false, Some("INTERFACE=eth0\n"), Some("up\n")),
                         ("wlan0", true, false, Some("DEVTYPE=wlan\n"), Some("up\n"))], None, Some(&["wlan0"]));
        item_exato("probe_macos", Some("target_os = \"macos\""), PROBE_MACOS);
    }

    #[test]
    fn r85c_l6_raiz_e_sys_class_net() {
        assert_eq!(RAIZ_SYSFS, "/sys/class/net");
        let f = producao();
        let literais = literais_de_producao(&f);
        assert_eq!(literais.iter().filter(|l| *l == "/sys/class/net").count(), 1, "o literal da raiz real existe UMA vez");
        item_exato("RAIZ_SYSFS", Some("any (test , target_os = \"linux\")"),
            "#[cfg(any(test, target_os = \"linux\"))] const RAIZ_SYSFS: &str = \"/sys/class/net\";");
        // probe_linux usa RAIZ_SYSFS e nenhum literal: o item inteiro é a chamada
        item_exato("probe_linux", Some("target_os = \"linux\""), PROBE_LINUX);
        // um rádio PCI (só phy80211/, nome wlp*) ativo é visto pela regra: WifiActive
        veredito_sysfs(&[("wlp2s0", false, true, Some("INTERFACE=wlp2s0\n"), Some("up\n"))], None, Some(&["wlp2s0"]));
    }

    #[test]
    fn r85c_ficheiro_em_sys_class_net_nao_e_interface() {
        let sys = Sysfs::novo(&[("eth0", false, false, Some("INTERFACE=eth0\n"), Some("up\n"))]);
        std::fs::write(sys.0.join("bonding_masters"), "").unwrap();
        assert_eq!(probe_sysfs(&sys.0), Ok(()), "bonding_masters é um ficheiro do módulo bonding, não uma interface");
        assert_eq!(ler_entrada(&sys.0.join("bonding_masters"), "bonding_masters".into()), EntradaSysfs::NaoDiretorio);
    }

    // cfg(unix) no teste inteiro: o objeto do teste é o symlink pendurado (std::os::unix::fs::symlink) — accept v3 §6.2.
    #[cfg(unix)]
    #[test]
    fn r85c_metadata_ilegivel_continua_indeterminada() {
        let sys = Sysfs::novo(&[("eth0", false, false, Some("INTERFACE=eth0\n"), Some("up\n"))]);
        // um symlink pendurado: metadata() falha — não se sabe o que é, logo INDETERMINADO (fail-closed)
        std::os::unix::fs::symlink(sys.0.join("nao-existe"), sys.0.join("wlx0")).unwrap();
        assert_eq!(probe_sysfs(&sys.0), Err(NetworkPolicyError::ProbeFailed {
            probe: "sysfs /sys/class/net",
            error: "estado WiFi indeterminado: wlx0=metadata ilegivel".into(),
        }));
    }

    /// No /sys REAL do runner (CI ubuntu-24.04), com ORÁCULO INDEPENDENTE: a classificação esperada de cada entrada é
    /// calculada só com `std::fs` e uma tabela escrita à mão (nenhuma função do produto), e o `probe_linux()` real tem de
    /// dar o veredito que esse oráculo calcula. NÃO assume que não há WiFi.
    #[cfg(target_os = "linux")]
    #[test]
    fn r85c_sys_real_classificacao_coerente() {
        #[derive(Debug, PartialEq)]
        enum Esperado { NaoInterface, Cabo, WifiAtiva, WifiDesligada, Indeterminada }
        let raiz = std::path::Path::new("/sys/class/net");
        let mut nomes = Vec::new();
        let mut ativas: Vec<String> = Vec::new();
        let mut indeterminadas = 0usize;
        for e in std::fs::read_dir(raiz).expect("/sys/class/net no runner") {
            let e = e.expect("entrada legível no runner");
            let nome = e.file_name().to_string_lossy().to_string();
            let p = e.path();
            let esperado = match std::fs::metadata(&p) {
                Err(_) => Esperado::Indeterminada,
                Ok(m) if !m.is_dir() => Esperado::NaoInterface,
                Ok(_) => {
                    let uevent = std::fs::read_to_string(p.join("uevent"));
                    let devtype_wlan = uevent.as_ref().map(|u| u.lines().any(|l| l.trim() == "DEVTYPE=wlan")).unwrap_or(false);
                    let wifi = p.join("wireless").is_dir() || p.join("phy80211").exists() || nome.starts_with("wl") || devtype_wlan;
                    if !wifi && uevent.is_err() {
                        Esperado::Indeterminada
                    } else if !wifi {
                        Esperado::Cabo
                    } else {
                        match std::fs::read_to_string(p.join("operstate")).map(|o| o.trim().to_string()).as_deref() {
                            Ok("up") => Esperado::WifiAtiva,
                            Ok("down") | Ok("lowerlayerdown") | Ok("notpresent") => Esperado::WifiDesligada,
                            _ => Esperado::Indeterminada,
                        }
                    }
                }
            };
            eprintln!("INVENTARIO {nome}: {esperado:?}");
            match esperado {
                Esperado::WifiAtiva => ativas.push(nome.clone()),
                Esperado::Indeterminada => indeterminadas += 1,
                _ => {}
            }
            if nome == "lo" {
                assert_eq!(esperado, Esperado::Cabo, "lo existe, é diretório e não é WiFi");
                let lo_type = std::fs::read_to_string(p.join("type")).unwrap_or_default();
                assert_eq!(lo_type.trim(), "772", "lo é ARPHRD_LOOPBACK (772)");
            }
            if nome == "bonding_masters" {
                assert_eq!(esperado, Esperado::NaoInterface, "bonding_masters é ficheiro, não interface");
            }
            nomes.push(nome);
        }
        assert!(nomes.iter().any(|n| n == "lo"), "o runner tem de ter `lo`: {nomes:?}");
        let real = probe_linux();
        match real {
            Err(NetworkPolicyError::WifiActive { mut interfaces }) => {
                interfaces.sort();
                ativas.sort();
                assert_eq!(interfaces, ativas, "WifiActive com as interfaces que o oráculo vê ativas");
            }
            Err(NetworkPolicyError::ProbeFailed { .. }) => {
                assert!(ativas.is_empty() && indeterminadas > 0, "ProbeFailed sem indeterminada no oráculo: {real:?}");
            }
            Ok(()) => assert!(ativas.is_empty() && indeterminadas == 0, "Ok com o oráculo a ver WiFi ou dúvida"),
            Err(NetworkPolicyError::ProbeUnavailable { .. }) => panic!("Linux é suportado: {real:?}"),
        }
    }

    /// A API pública do led-hal neste ficheiro: a de 8b99cef (4 itens) + os 4 construtores da fonte (TD-040) — pelo AST: qualquer
    /// `pub` (incluindo `pub(crate)` e `pub` dentro de `impl`) fora de `#[cfg(test)]` conta.
    #[test]
    fn r85c_api_publica_inalterada() {
        use syn::visit::Visit;
        struct V(Vec<String>);
        impl<'ast> Visit<'ast> for V {
            fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
                if !e_cfg_test(&m.attrs) { syn::visit::visit_item_mod(self, m); }
            }
            fn visit_item(&mut self, i: &'ast syn::Item) {
                let vis = match i {
                    syn::Item::Enum(x) => Some((&x.vis, x.ident.to_string())),
                    syn::Item::Trait(x) => Some((&x.vis, x.ident.to_string())),
                    syn::Item::Struct(x) => Some((&x.vis, x.ident.to_string())),
                    syn::Item::Fn(x) => Some((&x.vis, x.sig.ident.to_string())),
                    syn::Item::Const(x) => Some((&x.vis, x.ident.to_string())),
                    syn::Item::Static(x) => Some((&x.vis, x.ident.to_string())),
                    syn::Item::Type(x) => Some((&x.vis, x.ident.to_string())),
                    syn::Item::Mod(x) => Some((&x.vis, x.ident.to_string())),
                    syn::Item::Use(x) => Some((&x.vis, tokens(&x.tree))),
                    _ => None,
                };
                if let Some((v, n)) = vis { if !matches!(v, syn::Visibility::Inherited) { self.0.push(n); } }
                syn::visit::visit_item(self, i);
            }
            fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
                if !matches!(f.vis, syn::Visibility::Inherited) { self.0.push(format!("impl fn {}", f.sig.ident)); }
            }
        }
        let mut v = V(vec![]);
        v.visit_file(&producao());
        v.0.sort();
        // TD-040 (Q8, P1): + os construtores da fonte da guarda; a prova vive em `saida_autorizada.rs`.
        // TD-040 adenda 4 (P-a): + `sonda_real`, `pub(crate)` — o predicado interno da proveniência da prova (só o crate o
        // vê; o `saida_autorizada.rs` é módulo irmão e precisa dele).
        assert_eq!(v.0, ["NetworkGuard", "NetworkPolicyError", "PermissiveGuard", "WifiBlockGuard", "impl fn com_comandos",
            "impl fn com_sysfs", "impl fn nao_suportada", "impl fn real", "impl fn sonda_real"]);
    }

    // ── R8.5c, correção por classe: os ADAPTADORES do macOS, com saídas REAIS capturadas (A1/A2/A4/A5) ───────────
    //
    // Fixtures em `fixtures/r85c-macos/` (README: origem, anonimização e limites). A corrida é construída com o exit
    // real (`ExitStatus::from_raw` da plataforma), por isso a leitura do exit é testada e não suposta. Correm em unix E no
    // Windows (accept v3 §6.2, opção 2): as mensagens com o exit calculam-se do próprio `ExitStatus`, sem literais.

    const NS_COM_WIFI: &str = include_str!("../fixtures/r85c-macos/networksetup_com_wifi.txt");
    const NS_SEM_WIFI: &str = include_str!("../fixtures/r85c-macos/networksetup_sem_wifi.DERIVADA.txt");
    const IFC_EN0_ATIVA: &str = include_str!("../fixtures/r85c-macos/ifconfig_en0_ativa.txt");
    const IFC_INATIVA: &str = include_str!("../fixtures/r85c-macos/ifconfig_en1_inativa.txt");
    // en0 com o WiFi DESLIGADO, capturado pelo proprietário (2026-11-28): flags UP,RUNNING e `status: inactive`.
    const IFC_EN0_WIFI_OFF: &str = include_str!("../fixtures/r85c-macos/ifconfig_en0_wifi_off.txt");
    const IFC_EN99_STDERR: &str = include_str!("../fixtures/r85c-macos/ifconfig_en99_inexistente.stderr.txt");

    /// O `ExitStatus` real de um processo que saiu com `codigo`, na representação da plataforma.
    #[cfg(unix)]
    fn estado_de_saida(codigo: i32) -> std::process::ExitStatus {
        use std::os::unix::process::ExitStatusExt;
        std::process::ExitStatus::from_raw(codigo << 8)
    }
    #[cfg(windows)]
    fn estado_de_saida(codigo: i32) -> std::process::ExitStatus {
        use std::os::windows::process::ExitStatusExt;
        std::process::ExitStatus::from_raw(codigo as u32)
    }

    fn corrida(codigo: i32, stdout: &str, stderr: &str) -> std::io::Result<std::process::Output> {
        Ok(std::process::Output {
            status: estado_de_saida(codigo),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        })
    }

    #[test]
    fn r85c_a_networksetup_real_capturado() {
        assert_eq!(portas_da_corrida(corrida(0, NS_COM_WIFI, "")), Ok(NS_COM_WIFI.to_string()));
        let lidas = |t: &str| portas_macos(t).into_iter().map(|(n, d)| format!("{n}={}", d.unwrap_or_default())).collect::<Vec<_>>();
        assert_eq!(lidas(NS_COM_WIFI), ["Thunderbolt Bridge=bridge0", "Wi-Fi=en0", "Thunderbolt 1=en1", "Thunderbolt 2=en2"]);
        assert_eq!(lidas(NS_SEM_WIFI), ["Thunderbolt Bridge=bridge0", "Thunderbolt 1=en1", "Thunderbolt 2=en2"]);
        // exit != 0 é ProbeFailed com o exit real (nunca a lista vazia = «sem WiFi»); a mensagem leva o Display do
        // próprio ExitStatus («exit status: 1» em unix, «exit code: 1» no Windows)
        let exit_1 = format!("exit status {}", estado_de_saida(1));
        assert_eq!(portas_da_corrida(corrida(1, "", "erro")), Err(NetworkPolicyError::ProbeFailed {
            probe: "networksetup -listallhardwareports", error: exit_1.clone() }));
        // … mesmo que o stdout traga uma lista (o exit decide, não o stdout — A5 do falsificador R8.5c)
        assert_eq!(portas_da_corrida(corrida(1, NS_COM_WIFI, "")), Err(NetworkPolicyError::ProbeFailed {
            probe: "networksetup -listallhardwareports", error: exit_1 }));
        // não correu → ProbeFailed com o erro do SO
        let nao_correu = portas_da_corrida(Err(std::io::Error::new(std::io::ErrorKind::NotFound, "sem networksetup")));
        assert_eq!(nao_correu, Err(NetworkPolicyError::ProbeFailed {
            probe: "networksetup -listallhardwareports", error: "sem networksetup".into() }));
    }

    #[test]
    fn r85c_a_ifconfig_real_capturado_ativa_inativa_inexistente() {
        assert_eq!(ifconfig_da_corrida(corrida(0, IFC_EN0_ATIVA, "")), Some((true, IFC_EN0_ATIVA.to_string())));
        assert_eq!(ifconfig_da_corrida(corrida(1, "", IFC_EN99_STDERR)), Some((false, String::new())),
            "o exit 1 real do ifconfig de uma interface inexistente não se perde");
        assert_eq!(ifconfig_da_corrida(Err(std::io::Error::other("sem ifconfig"))), None);
        // a regra inteira sobre as capturas reais (porta Wi-Fi = en0)
        let ativa = probe_macos_com(|| portas_da_corrida(corrida(0, NS_COM_WIFI, "")),
            so_en0(|_| ifconfig_da_corrida(corrida(0, IFC_EN0_ATIVA, ""))));
        assert_eq!(ativa, Err(NetworkPolicyError::WifiActive { interfaces: vec!["en0".into()] }));
        // WiFi desligado no en0 real: as flags dizem UP,RUNNING, mas quem decide é o `status: inactive` (adenda 1)
        assert!(IFC_EN0_WIFI_OFF.contains("RUNNING") && IFC_EN0_WIFI_OFF.contains("status: inactive"), "pré-condição da captura");
        assert_eq!(ifconfig_da_corrida(corrida(0, IFC_EN0_WIFI_OFF, "")), Some((true, IFC_EN0_WIFI_OFF.to_string())));
        let wifi_off = probe_macos_com(|| portas_da_corrida(corrida(0, NS_COM_WIFI, "")),
            so_en0(|_| ifconfig_da_corrida(corrida(0, IFC_EN0_WIFI_OFF, ""))));
        assert_eq!(wifi_off, Ok(()), "en0 com o WiFi desligado (status: inactive) é Desligada, apesar de UP,RUNNING");
        // caso à parte: o formato de OUTRA interface inativa (en1, Thunderbolt — não é WiFi) também lê `status: inactive`
        let outra_inativa = probe_macos_com(|| portas_da_corrida(corrida(0, NS_COM_WIFI, "")),
            so_en0(|_| ifconfig_da_corrida(corrida(0, IFC_INATIVA, ""))));
        assert_eq!(outra_inativa, Ok(()));
        let inexistente = probe_macos_com(|| portas_da_corrida(corrida(0, NS_COM_WIFI, "")),
            so_en0(|_| ifconfig_da_corrida(corrida(1, "", IFC_EN99_STDERR))));
        assert_eq!(inexistente, Err(NetworkPolicyError::ProbeFailed {
            probe: "ifconfig", error: "estado WiFi indeterminado: en0=ifconfig com exit != 0".into() }));
        let sem_wifi = probe_macos_com(|| portas_da_corrida(corrida(0, NS_SEM_WIFI, "")),
            so_en0(|i| panic!("a lista não tem a porta {i}")));
        assert_eq!(sem_wifi, Ok(()));
    }

    /// Um processo morto por SINAL (`code() == None`, `success() == false`) é falha FECHADA em CADA adaptador que lê
    /// um `ExitStatus` — `portas_da_corrida` e `ifconfig_da_corrida`, os únicos da produção. Mata S1a/S1b do falsificador
    /// R8.5c v3 (`code().is_some_and(|c| c != 0)` / `code().unwrap_or(0) != 0` tomariam o sinal por sucesso). Só unix: no
    /// Windows não há morte por sinal, e o teste inteiro é sobre ela.
    #[cfg(unix)]
    #[test]
    fn r85c_s1_processo_morto_por_sinal_e_falha_fechada_em_cada_adaptador() {
        use std::os::unix::process::ExitStatusExt;
        let sinal = std::process::ExitStatus::from_raw(9); // SIGKILL
        assert_eq!(sinal.code(), None, "pré-condição: morto por sinal, sem código de saída");
        assert!(!sinal.success(), "pré-condição: um sinal não é sucesso");
        let morto = |stdout: &str| -> std::io::Result<std::process::Output> {
            Ok(std::process::Output { status: sinal, stdout: stdout.as_bytes().to_vec(), stderr: Vec::new() })
        };
        // networksetup morto: ProbeFailed, com stdout vazio, com a lista inteira, ou cortado ANTES do bloco Wi-Fi
        let antes_do_wifi: String = NS_COM_WIFI.lines().take_while(|l| !l.contains("Wi-Fi")).map(|l| format!("{l}\n")).collect();
        assert!(!antes_do_wifi.contains("Wi-Fi") && !antes_do_wifi.is_empty(), "pré-condição: a lista cortada não tem o Wi-Fi");
        for out in ["", NS_COM_WIFI, antes_do_wifi.as_str()] {
            assert_eq!(portas_da_corrida(morto(out)), Err(NetworkPolicyError::ProbeFailed {
                probe: "networksetup -listallhardwareports", error: format!("exit status {sinal}") }), "stdout {out:?}");
        }
        // … e a regra inteira não arma: a lista cortada antes do Wi-Fi nunca vira «sem WiFi»
        let r = probe_macos_com(|| portas_da_corrida(morto(&antes_do_wifi)), |i| panic!("não se consulta o ifconfig de {i}"));
        assert!(matches!(r, Err(NetworkPolicyError::ProbeFailed { probe: "networksetup -listallhardwareports", .. })), "{r:?}");
        // ifconfig morto: o exit não-ok nunca se perde, qualquer que seja o stdout
        for out in ["", IFC_EN0_ATIVA, IFC_INATIVA] {
            assert_eq!(ifconfig_da_corrida(morto(out)), Some((false, out.to_string())), "stdout {out:?}");
        }
        // … e a regra inteira: um ifconfig morto que diga «status: inactive» é INDETERMINADO, nunca Desligada (Ok)
        let r = probe_macos_com(|| portas_da_corrida(corrida(0, NS_COM_WIFI, "")), so_en0(|_| ifconfig_da_corrida(morto(IFC_INATIVA))));
        assert_eq!(r, Err(NetworkPolicyError::ProbeFailed {
            probe: "ifconfig", error: "estado WiFi indeterminado: en0=ifconfig com exit != 0".into() }));
    }

    /// **A regra da classe S1 (falsificador R8.5c v3, rondas 8 e 8b): QUALQUER saída que não seja sucesso falha
    /// fechado, em cada adaptador que lê um `ExitStatus`.** Tabela de exits {1, 2, 4, 5, 10, 127, 255} (o `networksetup`
    /// real sai com 4, 5 e 10; o `ifconfig` com 1; 127 = comando não encontrado pelo shell; 255 = o máximo) e, em
    /// unix, o processo morto por sinal 9 (`code() == None`). `networksetup` → `ProbeFailed` com o Display do próprio
    /// exit, com stdout vazio, com a lista inteira ou cortada antes do Wi-Fi; `ifconfig` → `Some((false, stdout))`, e a
    /// regra inteira dá INDETERMINADO, nunca `Ok` nem `WifiActive`. Mata S1a/S1b/S1e/S1j: uma leitura do exit que só
    /// conhecesse o 0 e o 1, ou que tomasse um código desconhecido ou ausente por sucesso. É o `required_test` do fecho.
    #[test]
    fn r85c_s1_tabela_de_exits_falha_fechada_em_cada_adaptador() {
        // Em unix, também o processo morto por sinal 9; no Windows não há morte por sinal.
        let sinais: Vec<std::process::ExitStatus> = {
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                let sinal = std::process::ExitStatus::from_raw(9);
                assert_eq!(sinal.code(), None, "pré-condição: morto por sinal");
                vec![sinal]
            }
            #[cfg(not(unix))]
            {
                Vec::new()
            }
        };
        let estados: Vec<std::process::ExitStatus> =
            [1, 2, 4, 5, 10, 127, 255].into_iter().map(estado_de_saida).chain(sinais).collect();
        let antes_do_wifi: String = NS_COM_WIFI.lines().take_while(|l| !l.contains("Wi-Fi")).map(|l| format!("{l}\n")).collect();
        assert!(!antes_do_wifi.is_empty() && !antes_do_wifi.contains("Wi-Fi"), "pré-condição: a lista cortada não tem o Wi-Fi");
        for st in estados {
            assert!(!st.success(), "pré-condição: {st} não é sucesso");
            let saida = |stdout: &str| -> std::io::Result<std::process::Output> {
                Ok(std::process::Output { status: st, stdout: stdout.as_bytes().to_vec(), stderr: Vec::new() })
            };
            for out in ["", NS_COM_WIFI, antes_do_wifi.as_str()] {
                assert_eq!(portas_da_corrida(saida(out)), Err(NetworkPolicyError::ProbeFailed {
                    probe: "networksetup -listallhardwareports", error: format!("exit status {st}") }), "{st} com stdout {out:?}");
            }
            let r = probe_macos_com(|| portas_da_corrida(saida(&antes_do_wifi)), |i| panic!("{st}: não se consulta o ifconfig de {i}"));
            assert!(matches!(r, Err(NetworkPolicyError::ProbeFailed { probe: "networksetup -listallhardwareports", .. })), "{st}: {r:?}");
            for out in ["", IFC_EN0_ATIVA, IFC_EN0_WIFI_OFF, IFC_INATIVA] {
                assert_eq!(ifconfig_da_corrida(saida(out)), Some((false, out.to_string())), "{st} com stdout {out:?}");
                let r = probe_macos_com(|| portas_da_corrida(corrida(0, NS_COM_WIFI, "")), so_en0(|_| ifconfig_da_corrida(saida(out))));
                assert_eq!(r, Err(NetworkPolicyError::ProbeFailed {
                    probe: "ifconfig", error: "estado WiFi indeterminado: en0=ifconfig com exit != 0".into() }), "{st} com stdout {out:?}");
            }
        }
    }

    /// Os adaptadores reais de produção são EXATAMENTE «correr o comando + a função pura testada acima» (AST).
    #[test]
    fn r85c_a_adaptadores_sao_so_a_corrida() {
        item_exato("networksetup_real", Some("target_os = \"macos\""), r#"
            #[cfg(target_os = "macos")]
            fn networksetup_real() -> Result<String, NetworkPolicyError> {
                portas_da_corrida(std::process::Command::new("/usr/sbin/networksetup").arg("-listallhardwareports").output())
            }"#);
        item_exato("ifconfig_real", Some("target_os = \"macos\""), r#"
            #[cfg(target_os = "macos")]
            fn ifconfig_real(iface: &str) -> Option<(bool, String)> {
                ifconfig_da_corrida(std::process::Command::new("/sbin/ifconfig").args(["-v", iface]).output())
            }"#);
    }

    /// No macOS REAL (este Mac e o runner macos-26), com ORÁCULO INDEPENDENTE: os comandos são corridos pelo próprio
    /// teste e lidos com regras escritas aqui; os adaptadores e o `probe_macos()` reais têm de concordar. Mata A1/A2
    /// (adaptador constante ou vazio) e A4/A5 (exit ignorado) sem assumir o estado do WiFi.
    #[cfg(target_os = "macos")]
    #[test]
    fn r85c_a_adaptadores_reais_contra_oraculo_independente() {
        use std::process::Command;
        let ns = Command::new("/usr/sbin/networksetup").arg("-listallhardwareports").output().expect("networksetup");
        assert!(ns.status.success());
        let ns_txt = String::from_utf8_lossy(&ns.stdout).to_string();
        assert_eq!(networksetup_real(), Ok(ns_txt.clone()), "o adaptador devolve o stdout real do networksetup");
        // estado de cada interface: a linha `status:` (o resto do ifconfig tem contadores que mudam entre corridas)
        let status = |t: &str| t.lines().map(str::trim).filter(|l| l.starts_with("status:")).map(String::from).collect::<Vec<_>>();
        let lista = Command::new("/sbin/ifconfig").arg("-l").output().expect("ifconfig -l");
        let ifaces: Vec<String> = String::from_utf8_lossy(&lista.stdout).split_whitespace().map(String::from).collect();
        let mut ativas_vistas = 0usize;
        for i in &ifaces {
            let o = Command::new("/sbin/ifconfig").arg(i).output().expect("ifconfig");
            let (ok, txt) = ifconfig_real(i).expect("o ifconfig corre");
            assert_eq!(ok, o.status.success(), "{i}: exit");
            assert_eq!(status(&txt), status(&String::from_utf8_lossy(&o.stdout)), "{i}: linha status");
            if status(&txt) == ["status: active"] { ativas_vistas += 1; }
        }
        assert!(ativas_vistas > 0, "pré-condição do controlo de A1: nenhuma interface ativa nesta máquina ({ifaces:?})");
        let inexistente = Command::new("/sbin/ifconfig").arg("lumyxnao0").output().expect("ifconfig");
        assert!(!inexistente.status.success());
        assert_eq!(ifconfig_real("lumyxnao0").map(|(ok, _)| ok), Some(false), "o exit != 0 real chega ao veredito");
        // o veredito real: oráculo independente sobre as mesmas corridas
        let mut portas = Vec::new();
        let mut linhas = ns_txt.lines().map(str::trim);
        while let Some(l) = linhas.next() {
            if let Some(nome) = l.strip_prefix("Hardware Port: ") {
                if let Some(d) = linhas.next().and_then(|d| d.strip_prefix("Device: ")) { portas.push((nome.to_string(), d.to_string())); }
            }
        }
        let (mut ativas, mut duvida) = (Vec::new(), portas.is_empty());
        for (nome, w) in &portas {
            let o = Command::new("/sbin/ifconfig").args(["-v", w]).output().expect("ifconfig");
            let txt = String::from_utf8_lossy(&o.stdout).to_string();
            let tem = |linha: &str| txt.lines().any(|l| l.trim() == linha);
            let radio = nome == "Wi-Fi" || nome == "AirPort" || tem("type: Wi-Fi");
            let suspeito = ["wi-fi", "wifi", "airport", "wlan", "wireless", "802.11"].iter().any(|i| nome.to_lowercase().contains(i));
            if o.status.success() && !radio && !suspeito && (tem("type: Ethernet") || tem("type: IP over Thunderbolt")) { continue; }
            match (o.status.success(), status(&txt).as_slice()) {
                (true, [s]) if s == "status: active" && radio => ativas.push(w.clone()),
                (true, [s]) if s == "status: inactive" => {}
                _ => duvida = true,
            }
        }
        eprintln!("ORACULO portas={portas:?} ativas={ativas:?} duvida={duvida}");
        let real = probe_macos();
        match (&real, ativas.is_empty(), duvida) {
            (Err(NetworkPolicyError::WifiActive { interfaces }), false, _) => assert_eq!(interfaces, &ativas),
            (Err(NetworkPolicyError::ProbeFailed { .. }), true, true) => {}
            (Ok(()), true, false) => {}
            _ => panic!("probe_macos() real = {real:?}, oráculo: portas={portas:?} ativas={ativas:?} dúvida={duvida}"),
        }
    }

    // ── R8.5c, correção por classe: o MAPEAMENTO do read_dir (B1/B2) e o symlink para diretório (B5) ──────────────

    /// Um `Err` do `read_dir` continua `Err` na MESMA posição: nunca desaparece (B1, `flatten`) nem vira outra coisa (B2).
    #[test]
    fn r85c_b_mapear_entradas_preserva_err_na_posicao() {
        let entradas = vec![Ok("eth0"), Err(std::io::Error::other("EIO")), Ok("eth1"), Err(std::io::Error::other("EIO2"))];
        let mapeadas: Vec<std::io::Result<EntradaSysfs>> = mapear_entradas(entradas.into_iter(), cabo).collect();
        assert_eq!(mapeadas.len(), 4, "nenhuma entrada desaparece");
        assert_eq!(mapeadas[0].as_ref().ok(), Some(&cabo("eth0")));
        assert_eq!(mapeadas[1].as_ref().map_err(|e| e.to_string()).err().as_deref(), Some("EIO"));
        assert_eq!(mapeadas[2].as_ref().ok(), Some(&cabo("eth1")));
        assert_eq!(mapeadas[3].as_ref().map_err(|e| e.to_string()).err().as_deref(), Some("EIO2"));
        // e o probe_sysfs de produção é EXATAMENTE este (AST, o item inteiro): o read_dir real vai direto ao mapeamento,
        // sem nenhum `let` que o filtre antes (V-B1d/V-B2d do verifier R8.5c)
        item_exato("probe_sysfs", None, r#"
            fn probe_sysfs(raiz: &std::path::Path) -> Result<(), NetworkPolicyError> {
                const SONDA: &str = "sysfs /sys/class/net";

                if !raiz.exists() {
                    return Err(NetworkPolicyError::ProbeFailed { probe: SONDA, error: format!("{} not found", raiz.display()) });
                }
                let entradas = std::fs::read_dir(raiz).map_err(|e| NetworkPolicyError::ProbeFailed {
                    probe: SONDA,
                    error: format!("read_dir: {e}"),
                })?;
                classificar_entradas(SONDA, mapear_entradas(entradas, ler_dir_entry))
            }"#);
        item_exato("ler_dir_entry", None, r#"
            fn ler_dir_entry(e: std::fs::DirEntry) -> EntradaSysfs {
                ler_entrada(&e.path(), e.file_name().to_string_lossy().to_string())
            }"#);
        item_exato("mapear_entradas", None, r#"
            fn mapear_entradas<E>(
                entradas: impl Iterator<Item = std::io::Result<E>>,
                ler: impl Fn(E) -> EntradaSysfs,
            ) -> impl Iterator<Item = std::io::Result<EntradaSysfs>> {
                entradas.map(move |r| r.map(&ler))
            }"#);
    }

    /// O mapeamento sobre um DIRETÓRIO REAL, com o formato de /sys/class/net: diretório, symlink para diretório (como
    /// TODAS as interfaces reais do sysfs), ficheiro e symlink pendurado. Oráculo independente: `std::fs` + tabela à mão.
    /// Só unix: dois dos quatro casos são symlinks, e sem eles o teste perde o objeto (accept v3 §6.2).
    #[cfg(unix)]
    #[test]
    fn r85c_b_mapeamento_read_dir_sobre_diretorio_real() {
        let sys = Sysfs::novo(&[("eth0", false, false, Some("INTERFACE=eth0\n"), Some("up\n"))]);
        let dev = Sysfs::novo(&[("wlan0", true, false, Some("DEVTYPE=wlan\n"), Some("up\n"))]);
        std::os::unix::fs::symlink(dev.0.join("wlan0"), sys.0.join("wlan0")).unwrap();
        std::fs::write(sys.0.join("bonding_masters"), "").unwrap();
        std::os::unix::fs::symlink(sys.0.join("nao-existe"), sys.0.join("wlx9")).unwrap();
        let mut vistas: Vec<(String, EntradaSysfs)> = mapear_entradas(std::fs::read_dir(&sys.0).unwrap(), ler_dir_entry)
            .map(|r| r.expect("entrada legível"))
            .map(|e| (match &e { EntradaSysfs::Interface { nome, .. } | EntradaSysfs::Ilegivel { nome, .. } => nome.clone(),
                                 EntradaSysfs::NaoDiretorio => "bonding_masters".into() }, e))
            .collect();
        vistas.sort_by(|a, b| a.0.cmp(&b.0));
        // oráculo independente: o que cada entrada É, só com std::fs (seguindo o symlink, como o kernel faz no sysfs)
        for (nome, e) in &vistas {
            let p = sys.0.join(nome);
            let link = std::fs::symlink_metadata(&p).unwrap().file_type().is_symlink();
            let tipo = match std::fs::metadata(&p) { Err(_) => "ilegivel", Ok(m) if m.is_dir() => "interface", Ok(_) => "nao_diretorio" };
            eprintln!("ORACULO {nome}: symlink={link} tipo={tipo}");
            let visto = match e { EntradaSysfs::Interface { .. } => "interface", EntradaSysfs::Ilegivel { .. } => "ilegivel",
                                  EntradaSysfs::NaoDiretorio => "nao_diretorio" };
            assert_eq!(visto, tipo, "{nome}");
        }
        let iface = |nome: &str, wireless: bool, uevent: &str| EntradaSysfs::Interface { nome: nome.into(), wireless,
            phy80211: false, uevent: Some(uevent.into()), operstate: Some("up\n".into()) };
        assert_eq!(vistas, vec![
            ("bonding_masters".to_string(), EntradaSysfs::NaoDiretorio),
            ("eth0".to_string(), iface("eth0", false, "INTERFACE=eth0\n")),
            ("wlan0".to_string(), iface("wlan0", true, "DEVTYPE=wlan\n")),
            ("wlx9".to_string(), EntradaSysfs::Ilegivel { nome: "wlx9".into(), porque: "metadata ilegivel".into() }),
        ]);
        // e o veredito de produção sobre esse diretório: a interface-symlink ativa vence a indeterminada
        assert_eq!(probe_sysfs(&sys.0), Err(NetworkPolicyError::WifiActive { interfaces: vec!["wlan0".into()] }));
    }

    /// Em unix (macOS e Linux): um symlink para diretório conta como interface (no sysfs real, todas as interfaces são
    /// symlinks para /sys/devices/…). Mata B5 (`symlink_metadata` em vez de `metadata`). O objeto é o symlink, por isso
    /// o cfg(unix) vai no teste inteiro (accept v3 §6.2); o sysfs só existe em Linux.
    #[cfg(unix)]
    #[test]
    fn r85c_b5_symlink_para_diretorio_e_interface() {
        let dev = Sysfs::novo(&[("wlp2s0", false, true, Some("INTERFACE=wlp2s0\n"), Some("up\n"))]);
        let sys = Sysfs::novo(&[]);
        std::os::unix::fs::symlink(dev.0.join("wlp2s0"), sys.0.join("wlp2s0")).unwrap();
        assert!(std::fs::symlink_metadata(sys.0.join("wlp2s0")).unwrap().file_type().is_symlink(), "pré-condição: é symlink");
        assert_eq!(ler_entrada(&sys.0.join("wlp2s0"), "wlp2s0".into()), EntradaSysfs::Interface {
            nome: "wlp2s0".into(), wireless: false, phy80211: true,
            uevent: Some("INTERFACE=wlp2s0\n".into()), operstate: Some("up\n".into()) });
        assert_eq!(probe_sysfs(&sys.0), Err(NetworkPolicyError::WifiActive { interfaces: vec!["wlp2s0".into()] }));
    }
}
