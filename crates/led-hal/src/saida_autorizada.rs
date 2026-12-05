//! `SaidaAutorizada` — a prova, em forma de tipo, de que uma saída de rede pode ser aberta (TD-040, ADR-0005).
//!
//! Até ao TD-040 a garantia do ADR-0005 era de ORQUESTRAÇÃO: quem abria a saída tinha de ter chamado o pré-voo
//! com os alvos certos. As rondas 8–8d do falsificador do TD-029 mostraram que esvaziar o argumento do pré-voo
//! (K8–K11) deixava o show tocar sobre WiFi ativo com o gate verde. A fronteira passa para o PONTO DE EFEITO:
//! abrir uma saída exige uma [`SaidaAutorizada`] que cubra cada alvo.
//!
//! - Só este módulo constrói uma `SaidaAutorizada` (campos privados; sem `Default`, `Clone` nem serde): por
//!   [`WifiBlockGuard::autorizar`] / [`WifiBlockGuard::autorizar_com_override`], depois de UM `check()`, ou por
//!   [`SaidaAutorizada::so_loopback`], função pura (Q2).
//! - A prova está ligada aos alvos para que foi emitida ([`SaidaAutorizada::cobre`]).
//! - `ProbeUnavailable` (plataforma sem sonda) não emite sem o override (Q4: altera a D1 de 2026-10-07).
//! - `WifiActive` nunca emite, com ou sem override.
//! - O token do override ([`AssumeNoWifi`]) vive aqui (Q3); em produção, só o parser da CLI do daemon o cria.

use crate::network_guard::{NetworkGuard, NetworkPolicyError, WifiBlockGuard};
use std::net::SocketAddr;

/// O operador passou `--assume-no-wifi` NESTA execução (TD-029 R8.5, NV10; movido para o led-hal no TD-040, Q3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssumeNoWifi {
    _so_pela_cli: (),
}

impl AssumeNoWifi {
    /// O único construtor. `Some` sse um dos argumentos é exatamente `--assume-no-wifi`.
    /// Em produção é chamado só pelo parser da CLI (`led-daemon-bin/src/main.rs`) — estrutural
    /// `o_token_do_override_so_nasce_no_parser_da_cli`.
    pub fn da_linha_de_comando<S: AsRef<str>>(argv: &[S]) -> Option<Self> {
        argv.iter()
            .any(|a| a.as_ref() == "--assume-no-wifi")
            .then_some(AssumeNoWifi { _so_pela_cli: () })
    }
}

/// Porque é que a prova foi emitida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origem {
    /// A guarda mediu e não há WiFi ativo.
    Verificada,
    /// A sonda falhou ou não existe, e o operador AFIRMOU com `--assume-no-wifi`.
    Override,
    /// Todos os alvos em loopback: nenhum datagrama atravessa interface.
    SoLoopback,
}

/// A prova. Campos privados e nenhum construtor fora deste módulo.
#[derive(Debug, PartialEq, Eq)]
pub struct SaidaAutorizada {
    alvos: Vec<SocketAddr>,
    origem: Origem,
    sonda: &'static str,
}

impl SaidaAutorizada {
    /// **Só loopback** (Q2, P4): `Some` sse a lista não é vazia e TODOS os alvos são loopback (`127.0.0.0/8`, `::1`).
    /// Um misto, só rede, multicast, link-local ou a lista vazia → `None`.
    pub fn so_loopback(alvos: &[SocketAddr]) -> Option<Self> {
        (!alvos.is_empty() && alvos.iter().all(|a| a.ip().is_loopback()))
            .then(|| SaidaAutorizada { alvos: alvos.to_vec(), origem: Origem::SoLoopback, sonda: "nenhuma (so loopback)" })
    }

    /// Esta prova cobre `alvo` (endereço E porta)?
    pub fn cobre(&self, alvo: &SocketAddr) -> bool {
        self.alvos.contains(alvo)
    }

    pub fn origem(&self) -> Origem {
        self.origem
    }

    pub fn alvos(&self) -> &[SocketAddr] {
        &self.alvos
    }

    /// O nome da guarda (e da fonte) que mediu, para o journal.
    pub fn sonda(&self) -> &'static str {
        self.sonda
    }
}

/// O resultado de UMA consulta à guarda: o que ela mediu (para o journal) e a prova, se foi emitida.
#[derive(Debug)]
pub struct Autorizacao {
    medido: Result<(), NetworkPolicyError>,
    prova: Option<SaidaAutorizada>,
}

impl Autorizacao {
    pub fn medido(&self) -> &Result<(), NetworkPolicyError> {
        &self.medido
    }

    pub fn prova(&self) -> Option<&SaidaAutorizada> {
        self.prova.as_ref()
    }

    pub fn em_partes(self) -> (Result<(), NetworkPolicyError>, Option<SaidaAutorizada>) {
        (self.medido, self.prova)
    }
}

impl WifiBlockGuard {
    /// Consulta a guarda UMA vez e emite a prova para `alvos` sse a medição deu `Ok(())`.
    pub fn autorizar(&self, alvos: &[SocketAddr]) -> Autorizacao {
        self.autorizar_com(alvos, None)
    }

    /// Como [`Self::autorizar`], com o override: uma sonda falhada ou inexistente emite com origem `Override`.
    /// WiFi ATIVO nunca emite.
    pub fn autorizar_com_override(&self, alvos: &[SocketAddr], afirmado: &AssumeNoWifi) -> Autorizacao {
        self.autorizar_com(alvos, Some(afirmado))
    }

    fn autorizar_com(&self, alvos: &[SocketAddr], afirmado: Option<&AssumeNoWifi>) -> Autorizacao {
        let medido = self.check();
        let origem = match (&medido, afirmado) {
            (Ok(()), _) => Some(Origem::Verificada),
            (Err(NetworkPolicyError::WifiActive { .. }), _) => None,
            (Err(NetworkPolicyError::ProbeFailed { .. }), Some(_)) => Some(Origem::Override),
            (Err(NetworkPolicyError::ProbeUnavailable { .. }), Some(_)) => Some(Origem::Override),
            (Err(NetworkPolicyError::ProbeFailed { .. }), None) => None,
            (Err(NetworkPolicyError::ProbeUnavailable { .. }), None) => None,
        };
        let prova = origem.map(|origem| SaidaAutorizada { alvos: alvos.to_vec(), origem, sonda: self.name() });
        Autorizacao { medido, prova }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn a(s: &str) -> SocketAddr {
        s.parse().unwrap()
    }

    // ── Q2/P4: so_loopback, tabela exaustiva ──────────────────────────────────────────────────────────

    #[test]
    fn so_loopback_por_tabela() {
        use std::net::ToSocketAddrs;
        let localhost: Vec<SocketAddr> = ("localhost", 4048).to_socket_addrs().unwrap().collect();
        assert!(!localhost.is_empty(), "premissa: localhost resolve");
        // (alvos, esperado: Some = emite SoLoopback) — escrito à mão
        let casos: Vec<(Vec<SocketAddr>, bool)> = vec![
            (vec![a("127.0.0.1:4048")], true),
            (vec![a("127.1.2.3:4048")], true),
            (vec![a("127.255.255.254:6454")], true),
            (vec![a("[::1]:4048")], true),
            (localhost.clone(), true),
            (vec![a("127.0.0.1:4048"), a("[::1]:5568")], true),
            (vec![], false),
            (vec![a("192.168.2.162:4048")], false),
            (vec![a("10.0.0.1:4048")], false),
            (vec![a("0.0.0.0:4048")], false),
            (vec![a("239.255.0.1:5568")], false),
            (vec![a("[ff02::1]:5568")], false),
            (vec![a("169.254.1.1:4048")], false),
            (vec![a("[fe80::1]:4048")], false),
            (vec![a("127.0.0.1:4048"), a("192.168.2.162:4048")], false),
            (vec![a("192.168.2.162:4048"), a("127.0.0.1:4048")], false),
            (vec![a("127.0.0.1:4048"), a("192.168.2.162:4048"), a("[::1]:4048")], false),
        ];
        for (alvos, esperado) in casos {
            let p = SaidaAutorizada::so_loopback(&alvos);
            assert_eq!(p.is_some(), esperado, "{alvos:?}");
            if let Some(p) = p {
                assert_eq!(p.origem(), Origem::SoLoopback);
                assert_eq!(p.alvos(), &alvos[..]);
                assert!(alvos.iter().all(|x| p.cobre(x)));
            }
        }
    }

    #[test]
    fn cobre_e_por_endereco_e_porta() {
        let p = SaidaAutorizada::so_loopback(&[a("127.0.0.1:4048")]).unwrap();
        assert!(p.cobre(&a("127.0.0.1:4048")));
        assert!(!p.cobre(&a("127.0.0.1:4049")), "outra porta não está coberta");
        assert!(!p.cobre(&a("127.0.0.2:4048")), "outro endereço não está coberto");
        assert!(!p.cobre(&a("192.168.2.162:4048")));
    }

    // ── autorizar × autorizar_com_override, sobre fontes injetadas ───────────────────────────────────────

    /// Um diretório com o formato de /sys/class/net: (nome, wireless/, operstate).
    struct Sysfs(std::path::PathBuf);
    impl Sysfs {
        fn novo(ifaces: &[(&str, bool, Option<&str>)]) -> Self {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static N: AtomicUsize = AtomicUsize::new(0);
            let raiz = std::env::temp_dir()
                .join(format!("lumyx-td040-sysfs-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
            let _ = std::fs::remove_dir_all(&raiz);
            std::fs::create_dir_all(&raiz).unwrap();
            for (nome, wireless, operstate) in ifaces {
                let d = raiz.join(nome);
                std::fs::create_dir_all(&d).unwrap();
                if *wireless {
                    std::fs::create_dir_all(d.join("wireless")).unwrap();
                }
                std::fs::write(d.join("uevent"), format!("INTERFACE={nome}\n")).unwrap();
                if let Some(o) = operstate {
                    std::fs::write(d.join("operstate"), o).unwrap();
                }
            }
            Sysfs(raiz)
        }
    }
    impl Drop for Sysfs {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const PORTAS_EN0: &str = "Hardware Port: Wi-Fi\nDevice: en0\nEthernet Address: aa\n\nHardware Port: Ethernet\nDevice: en1\n";

    fn comandos(portas: Result<&'static str, ()>, ifconfig: Option<(bool, &'static str)>) -> WifiBlockGuard {
        WifiBlockGuard::com_comandos(
            Arc::new(move || {
                portas.map(str::to_string).map_err(|()| NetworkPolicyError::ProbeFailed {
                    probe: "networksetup -listallhardwareports",
                    error: "exit status: 1".into(),
                })
            }),
            Arc::new(move |_: &str| ifconfig.map(|(ok, t)| (ok, t.to_string()))),
        )
    }

    /// A classe do que a guarda mediu.
    fn classe(r: &Result<(), NetworkPolicyError>) -> &'static str {
        match r {
            Ok(()) => "ok",
            Err(NetworkPolicyError::WifiActive { .. }) => "wifi_ativo",
            Err(NetworkPolicyError::ProbeFailed { .. }) => "falhou",
            Err(NetworkPolicyError::ProbeUnavailable { .. }) => "nao_suportada",
        }
    }

    /// (nome, guarda, medido esperado, origem sem flag, origem com flag).
    type Caso = (&'static str, WifiBlockGuard, &'static str, Option<Origem>, Option<Origem>);

    #[test]
    fn autorizar_por_tabela_de_fontes_e_override() {
        let alvos = [a("192.168.2.162:4048"), a("192.168.2.163:4048")];
        let flag = AssumeNoWifi::da_linha_de_comando(&["--assume-no-wifi"]).unwrap();
        let wlan_up = Sysfs::novo(&[("eth0", false, Some("up\n")), ("wlan0", true, Some("up\n"))]);
        let wlan_down = Sysfs::novo(&[("eth0", false, Some("up\n")), ("wlan0", true, Some("down\n"))]);
        let wlan_dormant = Sysfs::novo(&[("wlan0", true, Some("dormant\n"))]);
        let wlan_ilegivel = Sysfs::novo(&[("wlan0", true, None)]);
        let so_cabo = Sysfs::novo(&[("eth0", false, Some("up\n"))]);
        let ausente = std::env::temp_dir().join("lumyx-td040-sysfs-que-nao-existe");
        // (guarda, medido esperado, origem sem flag, origem com flag) — escrito à mão
        let casos: Vec<Caso> = vec![
            ("sysfs wlan0 up", WifiBlockGuard::com_sysfs(wlan_up.0.clone()), "wifi_ativo", None, None),
            ("sysfs wlan0 down", WifiBlockGuard::com_sysfs(wlan_down.0.clone()), "ok", Some(Origem::Verificada), Some(Origem::Verificada)),
            ("sysfs wlan0 dormant", WifiBlockGuard::com_sysfs(wlan_dormant.0.clone()), "falhou", None, Some(Origem::Override)),
            ("sysfs operstate ilegivel", WifiBlockGuard::com_sysfs(wlan_ilegivel.0.clone()), "falhou", None, Some(Origem::Override)),
            ("sysfs so cabo", WifiBlockGuard::com_sysfs(so_cabo.0.clone()), "ok", Some(Origem::Verificada), Some(Origem::Verificada)),
            ("sysfs raiz ausente", WifiBlockGuard::com_sysfs(ausente.clone()), "falhou", None, Some(Origem::Override)),
            ("comandos en0 active", comandos(Ok(PORTAS_EN0), Some((true, "status: active\n"))), "wifi_ativo", None, None),
            ("comandos en0 inactive", comandos(Ok(PORTAS_EN0), Some((true, "status: inactive\n"))), "ok", Some(Origem::Verificada), Some(Origem::Verificada)),
            ("comandos ifconfig exit 1", comandos(Ok(PORTAS_EN0), Some((false, ""))), "falhou", None, Some(Origem::Override)),
            ("comandos ifconfig nao correu", comandos(Ok(PORTAS_EN0), None), "falhou", None, Some(Origem::Override)),
            ("comandos networksetup falhou", comandos(Err(()), None), "falhou", None, Some(Origem::Override)),
            ("nao suportada", WifiBlockGuard::nao_suportada(), "nao_suportada", None, Some(Origem::Override)),
        ];
        assert_eq!(casos.len(), 12);
        for (nome, g, medido, sem_flag, com_flag) in &casos {
            for (aut, esperado) in [(g.autorizar(&alvos), sem_flag), (g.autorizar_com_override(&alvos, &flag), com_flag)] {
                assert_eq!(classe(aut.medido()), *medido, "{nome}: medido");
                assert_eq!(aut.prova().map(|p| p.origem()), *esperado, "{nome}: origem");
                if let Some(p) = aut.prova() {
                    assert_eq!(p.alvos(), &alvos[..], "{nome}: a prova é para os alvos pedidos");
                    assert!(alvos.iter().all(|x| p.cobre(x)), "{nome}");
                    assert!(!p.cobre(&a("192.168.2.164:4048")), "{nome}: um alvo não pedido não está coberto");
                    assert_eq!(p.sonda(), g.name(), "{nome}: a prova diz que sonda mediu");
                }
            }
        }
    }

    #[test]
    fn as_fontes_injetadas_dizem_o_nome_e_a_real_nao_muda() {
        assert_eq!(WifiBlockGuard::real().name(), "WifiBlockGuard (WiFi-forbidden enforcement)");
        let s = Sysfs::novo(&[("eth0", false, Some("up\n"))]);
        for g in [WifiBlockGuard::com_sysfs(s.0.clone()), comandos(Ok(""), None), WifiBlockGuard::nao_suportada()] {
            assert!(g.name().contains("sonda injetada"), "{}", g.name());
        }
    }

    #[test]
    fn o_token_do_override_so_nasce_do_argumento_exato() {
        assert!(AssumeNoWifi::da_linha_de_comando(&["--assume-no-wifi"]).is_some());
        for nao in [&["--assume-no-wifi=1"][..], &["--Assume-No-Wifi"], &["assume-no-wifi"], &[" --assume-no-wifi"], &[]] {
            assert!(AssumeNoWifi::da_linha_de_comando(nao).is_none(), "{nao:?}");
        }
    }

    // ── Estruturais (syn) ────────────────────────────────────────────────────────────────────────────

    use quote::ToTokens;

    fn tokens(t: &impl ToTokens) -> String {
        t.to_token_stream().to_string()
    }

    /// `#[cfg(test)]` ou `#[cfg(all(test, …))]` (o `mod tests` do main.rs do daemon é `all(test, unix)`).
    fn e_cfg_test(attrs: &[syn::Attribute]) -> bool {
        attrs.iter().any(|a| {
            let t = tokens(&a.meta);
            a.path().is_ident("cfg") && (t == "cfg (test)" || t.starts_with("cfg (all (test ,"))
        })
    }

    /// A `SaidaAutorizada` e o `Autorizacao` não têm campos públicos nem derives que a deixem nascer ou duplicar
    /// fora daqui; o literal `SaidaAutorizada {` só existe em `so_loopback` e `autorizar_com`.
    fn verificar_prova(f: &syn::File) {
        use syn::visit::Visit;
        struct V { literais: Vec<String>, atual: Vec<String> }
        impl<'ast> Visit<'ast> for V {
            fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
                if !e_cfg_test(&m.attrs) { syn::visit::visit_item_mod(self, m); }
            }
            fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
                self.atual.push(f.sig.ident.to_string());
                syn::visit::visit_impl_item_fn(self, f);
                self.atual.pop();
            }
            fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
                self.atual.push(f.sig.ident.to_string());
                syn::visit::visit_item_fn(self, f);
                self.atual.pop();
            }
            fn visit_expr_struct(&mut self, e: &'ast syn::ExprStruct) {
                if e.path.segments.last().is_some_and(|s| s.ident == "SaidaAutorizada" || s.ident == "Self") {
                    self.literais.push(self.atual.last().cloned().unwrap_or_default());
                }
                syn::visit::visit_expr_struct(self, e);
            }
        }
        for it in &f.items {
            if let syn::Item::Struct(s) = it {
                if s.ident == "SaidaAutorizada" || s.ident == "Autorizacao" {
                    let derives: Vec<String> = s.attrs.iter().filter(|a| a.path().is_ident("derive")).map(tokens).collect();
                    for proibido in ["Clone", "Copy", "Default", "Deserialize", "Serialize"] {
                        assert!(!derives.iter().any(|d| d.contains(proibido)), "{}: derive {proibido} proibido", s.ident);
                    }
                    assert!(s.fields.iter().all(|c| matches!(c.vis, syn::Visibility::Inherited)), "{}: campo não privado", s.ident);
                }
            }
        }
        let mut v = V { literais: vec![], atual: vec![] };
        v.visit_file(f);
        v.literais.sort();
        assert_eq!(v.literais, ["autorizar_com", "so_loopback"], "a SaidaAutorizada só nasce nestes dois sítios");
    }

    #[test]
    fn a_prova_so_nasce_neste_modulo_sem_derives_nem_campos_publicos() {
        verificar_prova(&syn::parse_file(&include_str!("saida_autorizada.rs").replace("\r\n", "\n")).unwrap());
        // controlo negativo do próprio detetor (KB-012)
        for isca in [
            "#[derive(Debug, Clone)] pub struct SaidaAutorizada { alvos: u8 } fn so_loopback() { SaidaAutorizada { alvos: 1 }; } fn autorizar_com() { SaidaAutorizada { alvos: 1 }; }",
            "#[derive(Default)] pub struct SaidaAutorizada { alvos: u8 } fn so_loopback() { SaidaAutorizada { alvos: 1 }; } fn autorizar_com() { SaidaAutorizada { alvos: 1 }; }",
            "pub struct SaidaAutorizada { pub alvos: u8 } fn so_loopback() { SaidaAutorizada { alvos: 1 }; } fn autorizar_com() { SaidaAutorizada { alvos: 1 }; }",
            "pub struct SaidaAutorizada { alvos: u8 } fn so_loopback() { SaidaAutorizada { alvos: 1 }; } fn autorizar_com() { SaidaAutorizada { alvos: 1 }; } fn outra() { SaidaAutorizada { alvos: 2 }; }",
        ] {
            let f = syn::parse_file(isca).unwrap();
            assert!(std::panic::catch_unwind(|| verificar_prova(&f)).is_err(), "não visto: {isca}");
        }
    }

    /// As chamadas de produção (fora de `#[cfg(test)]`) a cada nome de função, ficheiro a ficheiro, nos `src/` de
    /// TODOS os crates do workspace (os `tests/` e `benches/` ficam de fora: não são produção).
    fn chamadas_de_producao(nomes: &[&str], fonte: &str) -> Vec<String> {
        use syn::visit::Visit;
        struct V<'n> { nomes: &'n [&'n str], achados: Vec<String> }
        impl<'ast> Visit<'ast> for V<'_> {
            fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
                if !e_cfg_test(&m.attrs) { syn::visit::visit_item_mod(self, m); }
            }
            fn visit_path(&mut self, p: &'ast syn::Path) {
                if let Some(s) = p.segments.last() {
                    if self.nomes.contains(&s.ident.to_string().as_str()) { self.achados.push(tokens(p).replace(' ', "")); }
                }
                syn::visit::visit_path(self, p);
            }
            fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
                if self.nomes.contains(&m.method.to_string().as_str()) { self.achados.push(format!(".{}", m.method)); }
                syn::visit::visit_expr_method_call(self, m);
            }
            fn visit_use_rename(&mut self, r: &'ast syn::UseRename) {
                if self.nomes.contains(&r.ident.to_string().as_str()) { self.achados.push(format!("use … {} as {}", r.ident, r.rename)); }
                syn::visit::visit_use_rename(self, r);
            }
        }
        let f = syn::parse_file(fonte).expect("fonte Rust válido");
        let mut v = V { nomes, achados: vec![] };
        v.visit_file(&f);
        v.achados
    }

    /// Os ficheiros `.rs` de produção do workspace: `crates/*/src/**`.
    fn fontes_de_producao() -> Vec<(String, String)> {
        fn andar(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() { andar(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
            }
        }
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
        let mut out = Vec::new();
        for c in std::fs::read_dir(&crates).unwrap() {
            let src = c.unwrap().path().join("src");
            if src.is_dir() { andar(&src, &mut out) }
        }
        out.sort();
        out.into_iter()
            .map(|p| {
                let nome = p.strip_prefix(&crates).unwrap().to_string_lossy().replace('\\', "/");
                (nome, std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n"))
            })
            .collect()
    }

    const INJETADAS: [&str; 3] = ["com_sysfs", "com_comandos", "nao_suportada"];

    #[test]
    fn nenhuma_fonte_injetada_em_producao() {
        let fontes = fontes_de_producao();
        assert!(fontes.len() >= 50, "premissa: leu os src do workspace ({})", fontes.len());
        assert!(fontes.iter().any(|(n, _)| n == "led-daemon-bin/src/run.rs"), "premissa: o daemon está na lista");
        let achados: Vec<(String, Vec<String>)> = fontes
            .iter()
            .map(|(n, t)| (n.clone(), chamadas_de_producao(&INJETADAS, t)))
            .filter(|(_, a)| !a.is_empty())
            .collect();
        assert!(achados.is_empty(), "fonte injetada chamada em produção (Q8): {achados:?}");
        // controlo negativo do detetor (KB-012)
        for isca in ["fn f() { let _ = led_hal::WifiBlockGuard::com_sysfs(p); }",
                     "fn f() { let _ = WifiBlockGuard::nao_suportada(); }",
                     "use led_hal::WifiBlockGuard; fn f() { let g = WifiBlockGuard::com_comandos(a, b); }",
                     "mod m { fn f() { let _ = super::WifiBlockGuard::com_sysfs(p); } }"] {
            assert!(!chamadas_de_producao(&INJETADAS, isca).is_empty(), "não visto: {isca}");
        }
        assert!(chamadas_de_producao(&INJETADAS, "#[cfg(test)] mod tests { fn f() { WifiBlockGuard::com_sysfs(p); } }").is_empty());
    }

    #[test]
    fn o_token_do_override_so_nasce_no_parser_da_cli() {
        let achados: Vec<(String, Vec<String>)> = fontes_de_producao()
            .into_iter()
            .map(|(n, t)| { let a = chamadas_de_producao(&["da_linha_de_comando"], &t); (n, a) })
            .filter(|(_, a)| !a.is_empty())
            .collect();
        let sitios: Vec<&str> = achados.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(sitios, ["led-daemon-bin/src/main.rs"], "em produção, só o parser da CLI cria o token (Q3): {achados:?}");
        assert_eq!(achados[0].1.len(), 1, "uma só criação no parser: {achados:?}");
    }
}
