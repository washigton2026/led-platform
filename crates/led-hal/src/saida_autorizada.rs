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

// ── TD-040 adenda 6, revisão 2 (P-c2): o SELO ─────────────────────────────────────────────────────────────────────
//
// A prova, a Autorizacao e o único caminho que as emite (autorizar / autorizar_com_override / autorizar_com) vivem neste
// módulo privado. Os campos da SaidaAutorizada são privados AO SELO: fora dele — no resto deste ficheiro, noutro módulo do
// led-hal, num `macro_rules!` de outro crate, num proc-macro — um literal `SaidaAutorizada { … }` é E0451, imposto pelo
// compilador e não por uma contagem de texto (a revisão 1 contava tokens e um macro do led-core passava ao lado: A1-core,
// 2026-12-11). O conteúdo do selo é fixado por impressão digital (`o_selo_e_o_unico_sitio_que_constroi_a_prova`):
// mudá-lo é uma decisão de accept. `#![forbid(unsafe_code)]` no lib.rs fecha transmute/zeroed/MaybeUninit.
pub use selo::{Autorizacao, SaidaAutorizada};

mod selo {
    use super::{AssumeNoWifi, Origem};
    use crate::network_guard::{NetworkGuard, NetworkPolicyError, WifiBlockGuard};
    use std::hash::BuildHasher;
    use std::net::SocketAddr;
    use std::sync::OnceLock;

    /// TD-040 adenda 6, revisões 7 e 8 (P-c7, P-c8): a chave do selo, aleatória por processo (SipHash com chaves do
    /// sistema operativo, `RandomState`), criada na 1.ª prova e nunca exposta. Privada AO SELO: fora dele não há nome.
    /// Nasce num thread próprio que morre logo a seguir (V3-P10 do verificador): os `RandomState::new()` do mesmo
    /// thread partilham `k1` e incrementam `k0`, e um chamador que lesse o seguinte recuperava a chave por subtração; um
    /// thread novo tem chaves novas do sistema operativo, e ninguém mais lhe pede um `RandomState`.
    static CHAVE: OnceLock<std::collections::hash_map::RandomState> = OnceLock::new();

    /// A chave do selo, criada uma vez num thread próprio. Sem thread não há chave, e sem chave não há prova (falha fechada).
    fn chave() -> &'static std::collections::hash_map::RandomState {
        CHAVE.get_or_init(|| {
            std::thread::spawn(std::collections::hash_map::RandomState::new)
                .join()
                .expect("TD-040: a chave do selo nasce num thread próprio")
        })
    }

    /// A marca de uma prova: liga os alvos, a origem, a sonda e a proveniência à chave do processo. Uma prova forjada por
    /// cópia de bytes (transmute, um macro ou proc-macro que gere `unsafe`, um defeito do compilador: V3-P2b, P3, P5, P8,
    /// P9, R8) ou alterada depois de emitida não tem a marca certa, e `cobre`/`de_sonda_injetada` recusam-na.
    fn marca(alvos: &[SocketAddr], origem: Origem, sonda: &str, injetada: bool) -> u64 {
        let o: u8 = match origem { Origem::Verificada => 1, Origem::Override => 2, Origem::SoLoopback => 3 };
        chave().hash_one((alvos, o, sonda, injetada))
    }

    /// A prova. Campos privados e nenhum construtor fora deste módulo.
    #[derive(Debug, PartialEq, Eq)]
    pub struct SaidaAutorizada {
        alvos: Vec<SocketAddr>,
        origem: Origem,
        sonda: &'static str,
        /// TD-040 adenda 4 (P-a): `true` sse a guarda que emitiu NÃO mede com a sonda real (`WifiBlockGuard::sonda_real`).
        /// Privado e só escrito em `autorizar_com`/`so_loopback`: não há construtor público nem `Clone`/`Default`.
        injetada: bool,
        /// TD-040 revisão 7 (P-c7): `marca(alvos, origem, sonda, injetada)` no momento da emissão.
        selo: u64,
    }

    impl SaidaAutorizada {
        /// Esta prova foi emitida por este selo, neste processo, e não foi alterada?
        fn autentica(&self) -> bool {
            self.selo == marca(&self.alvos, self.origem, self.sonda, self.injetada)
        }

        /// **Só loopback** (Q2, P4): `Some` sse a lista não é vazia e TODOS os alvos são loopback (`127.0.0.0/8`, `::1`).
        /// Um misto, só rede, multicast, link-local ou a lista vazia → `None`.
        pub fn so_loopback(alvos: &[SocketAddr]) -> Option<Self> {
            let sonda = "nenhuma (so loopback)";
            (!alvos.is_empty() && alvos.iter().all(|a| a.ip().is_loopback())).then(|| SaidaAutorizada {
                alvos: alvos.to_vec(),
                origem: Origem::SoLoopback,
                sonda,
                injetada: false,
                selo: marca(alvos, Origem::SoLoopback, sonda, false),
            })
        }

        /// Esta prova cobre `alvo` (endereço E porta)? Uma prova sem a marca certa (P-c7) não cobre nada.
        pub fn cobre(&self, alvo: &SocketAddr) -> bool {
            self.autentica() && self.alvos.contains(alvo)
        }

        pub fn origem(&self) -> Origem {
            self.origem
        }

        pub fn alvos(&self) -> &[SocketAddr] {
            &self.alvos
        }

        /// O nome da guarda (e da fonte) que mediu, para o journal.
        /// TD-040 adenda 4 (P-a): `true` sse a prova foi emitida por uma `WifiBlockGuard` com sonda INJETADA. Os pontos de
        /// efeito recusam-na fora dos testes unitários do próprio crate (`cfg!(test)`), seja qual for o build. Uma prova
        /// `so_loopback` não mediu nada e dá `false`.
        pub fn de_sonda_injetada(&self) -> bool {
            // P-c7: uma prova sem a marca certa conta como injetada (o open recusa-a fora dos testes, antes de tudo).
            self.injetada || !self.autentica()
        }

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
            // P-c9 (V3-P11v): a proveniência é lida antes E depois da medição. Uma guarda que mude durante o `check()`
            // (só possível com `unsafe`) nunca passa de injetada a real.
            let sonda_antes = self.sonda_real();
            let medido = NetworkGuard::check(self);
            let origem = match (&medido, afirmado) {
                (Ok(()), _) => Some(Origem::Verificada),
                (Err(NetworkPolicyError::WifiActive { .. }), _) => None,
                (Err(NetworkPolicyError::ProbeFailed { .. }), Some(_)) => Some(Origem::Override),
                (Err(NetworkPolicyError::ProbeUnavailable { .. }), Some(_)) => Some(Origem::Override),
                (Err(NetworkPolicyError::ProbeFailed { .. }), None) => None,
                (Err(NetworkPolicyError::ProbeUnavailable { .. }), None) => None,
            };
            let injetada = !(sonda_antes && self.sonda_real());
            let sonda = NetworkGuard::name(self);
            let prova = origem.map(|origem| SaidaAutorizada {
                alvos: alvos.to_vec(),
                origem,
                sonda,
                injetada,
                selo: marca(alvos, origem, sonda, injetada),
            });
            Autorizacao { medido, prova }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network_guard::{NetworkGuard, NetworkPolicyError, WifiBlockGuard};
    use std::net::SocketAddr;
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
            /// TD-040 adenda 4 (A1, A1b): o interior de QUALQUER macro (invocada ou definida com `macro_rules!`) é lido
            /// como palavras — `vec![…]`, `thread_local!{…}`, `println!`, `format_args!`, macros locais. O syn não
            /// percorre os tokens de uma macro; sem isto, `vec![WifiBlockGuard::com_comandos(…)]` passava (ronda 1).
            fn visit_macro(&mut self, m: &'ast syn::Macro) {
                let corpo = m.tokens.to_string();
                for palavra in corpo.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
                    if self.nomes.contains(&palavra) {
                        self.achados.push(format!("{}!{{… {palavra} …}}", tokens(&m.path).replace(' ', "")));
                    }
                }
                syn::visit::visit_macro(self, m);
            }
        }
        let f = syn::parse_file(fonte).expect("fonte Rust válido");
        // TD-040 adenda 4 (P-a): um ficheiro inteiro só de testes (`#![cfg(test)]` / `#![cfg(all(test, …))]` no topo)
        // não é produção — é o caso do `led-daemon-bin/src/testes_sonda_de_rede.rs`.
        if e_cfg_test(&f.attrs) {
            return vec![];
        }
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
                     "mod m { fn f() { let _ = super::WifiBlockGuard::com_sysfs(p); } }",
                     // TD-040 adenda 4 (A1): as formas dentro de macros e as indiretas
                     "fn f() { let g = vec![led_hal::WifiBlockGuard::com_comandos(a, b)].remove(0); }",
                     "thread_local! { static G: led_hal::WifiBlockGuard = led_hal::WifiBlockGuard::com_sysfs(p); }",
                     "fn f() { println!(\"{}\", WifiBlockGuard::nao_suportada().name()); }",
                     "macro_rules! guarda { () => { WifiBlockGuard::com_comandos(a, b) } } fn f() { let _ = guarda!(); }",
                     "fn f() { let _ = format_args!(\"{:?}\", WifiBlockGuard::com_sysfs(p).check()); }",
                     "fn f() { let mk = led_hal::WifiBlockGuard::com_sysfs; let _ = mk(p); }",
                     "pub use led_hal::WifiBlockGuard as G; fn f() { let _ = G::nao_suportada(); }"] {
            assert!(!chamadas_de_producao(&INJETADAS, isca).is_empty(), "não visto: {isca}");
        }
        assert!(chamadas_de_producao(&INJETADAS, "#[cfg(test)] mod tests { fn f() { WifiBlockGuard::com_sysfs(p); } }").is_empty());
        assert!(chamadas_de_producao(&INJETADAS, "#[cfg(test)] mod tests { fn f() { let _ = vec![WifiBlockGuard::com_sysfs(p)]; } }").is_empty());
        // um ficheiro só de testes não conta; o mesmo corpo sem o atributo de ficheiro conta (o salto não é vácuo)
        assert!(chamadas_de_producao(&INJETADAS, "#![cfg(all(test, unix))] fn f() { WifiBlockGuard::com_sysfs(p); }").is_empty());
        assert!(!chamadas_de_producao(&INJETADAS, "#![cfg(unix)] fn f() { WifiBlockGuard::com_sysfs(p); }").is_empty());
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
        // TD-040 adenda 4 (A1b): o token fabricado dentro de macros e por referência também é visto (KB-012)
        for isca in ["fn f() { let _ = vec![led_hal::AssumeNoWifi::da_linha_de_comando(&[\"--assume-no-wifi\"])]; }",
                     "thread_local! { static A: Option<AssumeNoWifi> = AssumeNoWifi::da_linha_de_comando(&[x]); }",
                     "macro_rules! ovr { () => { AssumeNoWifi::da_linha_de_comando(&[x]) } }",
                     "fn f() { let p = AssumeNoWifi::da_linha_de_comando::<&str>; }"] {
            assert!(!chamadas_de_producao(&["da_linha_de_comando"], isca).is_empty(), "não visto: {isca}");
        }
    }

    // ── TD-040 adenda 4 (P-a): a proveniência da prova vem da `Fonte`, não do nome ─────────────────────────

    /// A guarda real é a única com `sonda_real()`; as três sondas injetadas não. A prova herda isto: uma prova emitida
    /// por uma sonda injetada é `de_sonda_injetada()` — também a do override —, e uma prova `so_loopback` não.
    #[test]
    fn a_proveniencia_vem_da_fonte_e_nao_do_nome() {
        let real = WifiBlockGuard::real();
        assert!(real.sonda_real(), "a guarda real mede com a sonda do SO");
        let sysfs = WifiBlockGuard::com_sysfs(std::path::PathBuf::from("/nao/existe"));
        let comandos = WifiBlockGuard::com_comandos(Arc::new(|| Ok("Hardware Port: Ethernet\nDevice: en1\n".into())), Arc::new(|_: &str| Some((true, "\tstatus: active\n\ttype: Ethernet\n".into()))));
        let nenhuma = WifiBlockGuard::nao_suportada();
        for (nome, g) in [("sysfs", &sysfs), ("comandos", &comandos), ("nao_suportada", &nenhuma)] {
            assert!(!g.sonda_real(), "{nome}: uma sonda injetada nunca é a real");
        }
        let alvos = [a("198.51.100.10:4048")];
        let p = comandos.autorizar(&alvos).em_partes().1.expect("a sonda injetada mede «sem WiFi» e emite");
        assert_eq!(p.origem(), Origem::Verificada, "premissa: a origem continua a dizer o que a medição deu");
        assert!(p.de_sonda_injetada(), "a proveniência marca a prova da sonda injetada");
        let flag = AssumeNoWifi::da_linha_de_comando(&["--assume-no-wifi"]).expect("o argumento exato");
        let p = nenhuma.autorizar_com_override(&alvos, &flag).em_partes().1.expect("override com a sonda inexistente");
        assert_eq!(p.origem(), Origem::Override);
        assert!(p.de_sonda_injetada(), "o override de uma sonda injetada também fica marcado");
        let lo = SaidaAutorizada::so_loopback(&[a("127.0.0.1:4048")]).expect("loopback");
        assert!(!lo.de_sonda_injetada(), "só loopback não mediu nada: não é injetada");
        // e o nome não decide: dois nomes diferentes de sondas injetadas, a mesma proveniência
        assert_ne!(sysfs.name(), comandos.name());
    }

    // ── TD-040 adenda 5 (P-b): os pontos de decisão da proveniência têm a FORMA EXATA ─────────────────────
    //
    // A ronda G2 sobre a8b05c3 (2026-12-09) achou A2r: `let injetada = !self.sonda_real() && cfg!(debug_assertions);`
    // deixava a prova de uma sonda injetada sem marca em release, com a suite toda verde (a CI só corre debug). Qualquer
    // conjunção que seja verdadeira na CI e falsa em produção (`cfg!(…)`, `env!`, `std::env`, …) faz o mesmo. Por isso
    // não se procuram palavras: cada ponto de decisão tem de ser, token a token, a forma aceite.
    //   1. `autorizar_com`: exatamente um `let injetada = !(sonda_antes && self.sonda_real());` e o literal usa o campo abreviado
    //      `injetada`; `so_loopback`: `injetada: false`.
    //   2. `de_sonda_injetada()`: o corpo é `{ self.injetada }`; nenhum outro acesso a `.injetada` em produção.
    //   3. `WifiBlockGuard::sonda_real()` (network_guard.rs): o `match` aceite, braço a braço.

    fn forma(src: &str) -> String {
        tokens(&syn::parse_str::<syn::Expr>(src).expect("forma aceite parse"))
    }

    fn verificar_proveniencia_exata(saida: &syn::File, guarda: &syn::File) {
        use syn::visit::Visit;
        #[derive(Default)]
        struct V { atual: Vec<String>, lets: Vec<(String, String)>, campos: Vec<(String, String)>, acessos: Vec<String>, getter: Vec<String> }
        impl<'ast> Visit<'ast> for V {
            fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
                if !e_cfg_test(&m.attrs) { syn::visit::visit_item_mod(self, m); }
            }
            fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
                if f.sig.ident == "de_sonda_injetada" { self.getter.push(tokens(&f.block)); }
                self.atual.push(f.sig.ident.to_string());
                syn::visit::visit_impl_item_fn(self, f);
                self.atual.pop();
            }
            fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
                self.atual.push(f.sig.ident.to_string());
                syn::visit::visit_item_fn(self, f);
                self.atual.pop();
            }
            fn visit_local(&mut self, l: &'ast syn::Local) {
                if tokens(&l.pat) == "injetada" {
                    let init = l.init.as_ref().map(|i| tokens(&i.expr)).unwrap_or_default();
                    self.lets.push((self.atual.last().cloned().unwrap_or_default(), init));
                }
                syn::visit::visit_local(self, l);
            }
            fn visit_expr_struct(&mut self, e: &'ast syn::ExprStruct) {
                if e.path.segments.last().is_some_and(|s| s.ident == "SaidaAutorizada" || s.ident == "Self") {
                    for c in &e.fields {
                        if tokens(&c.member) == "injetada" {
                            let valor = if c.colon_token.is_some() { tokens(&c.expr) } else { "<abreviado>".to_string() };
                            self.campos.push((self.atual.last().cloned().unwrap_or_default(), valor));
                        }
                    }
                }
                syn::visit::visit_expr_struct(self, e);
            }
            fn visit_expr_field(&mut self, e: &'ast syn::ExprField) {
                if tokens(&e.member) == "injetada" { self.acessos.push(self.atual.last().cloned().unwrap_or_default()); }
                syn::visit::visit_expr_field(self, e);
            }
        }
        let mut v = V::default();
        v.visit_file(saida);
        assert_eq!(v.lets, vec![("autorizar_com".to_string(), forma("!(sonda_antes && self.sonda_real())"))],
            "o único `let injetada` é `!(sonda_antes && self.sonda_real())` em autorizar_com (A2r, P-c9)");
        let mut campos = v.campos.clone();
        campos.sort();
        assert_eq!(campos, vec![("autorizar_com".to_string(), "<abreviado>".to_string()), ("so_loopback".to_string(), "false".to_string())],
            "o campo injetada: abreviado em autorizar_com, `false` em so_loopback");
        assert_eq!(v.getter, vec![tokens(&syn::parse_str::<syn::Block>("{ self.injetada || !self.autentica() }").unwrap())],
            "de_sonda_injetada() devolve o campo, ou true se a prova não tem a marca certa (P-c7), e nada mais");
        assert_eq!(v.acessos, vec!["autentica".to_string(), "de_sonda_injetada".to_string()], "o campo injetada só é lido na verificação da marca (P-c7) e no getter");
        // 3. o `match` de sonda_real, na guarda
        let mut corpo = None;
        for it in &guarda.items {
            if let syn::Item::Impl(i) = it {
                if tokens(&i.self_ty) == "WifiBlockGuard" {
                    for ii in &i.items {
                        if let syn::ImplItem::Fn(x) = ii {
                            if x.sig.ident == "sonda_real" { assert!(corpo.is_none(), "sonda_real definida duas vezes"); corpo = Some(tokens(&x.block)); }
                        }
                    }
                }
            }
        }
        let aceite = tokens(&syn::parse_str::<syn::Block>(
            "{ match self.fonte { Fonte::Real => true, Fonte::Sysfs(_) | Fonte::Comandos { .. } | Fonte::NaoSuportada => false, } }",
        ).unwrap());
        assert_eq!(corpo.expect("WifiBlockGuard::sonda_real existe"), aceite, "sonda_real(): só Fonte::Real é real, sem condições");
    }

    #[test]
    fn os_pontos_de_decisao_da_proveniencia_tem_a_forma_exata() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let saida = std::fs::read_to_string(src.join("saida_autorizada.rs")).unwrap().replace("\r\n", "\n");
        let guarda = std::fs::read_to_string(src.join("network_guard.rs")).unwrap().replace("\r\n", "\n");
        let p = |s: &str| syn::parse_file(s).expect("parse");
        verificar_proveniencia_exata(&p(&saida), &p(&guarda));
        // controlos negativos (KB-012): cada mutação muda o código de produção e tem de reprovar.
        let lets = "let injetada = !(sonda_antes && self.sonda_real());";
        let isca_saida = [
            ("A2r debug_assertions", saida.replacen(lets, "let injetada = !(sonda_antes && self.sonda_real()) && cfg!(debug_assertions);", 1)),
            ("A2r env", saida.replacen(lets, "let injetada = !(sonda_antes && self.sonda_real()) && std::env::var(\"CI\").is_ok();", 1)),
            ("injetada sempre false", saida.replacen(lets, "let injetada = false;", 1)),
            ("let de novo", saida.replacen(lets, "let injetada = !(sonda_antes && self.sonda_real()); let injetada = injetada && cfg!(test);", 1)),
            ("campo com valor", saida.replacen("                injetada,\n                selo: marca(alvos, origem, sonda, injetada),", "                injetada: injetada && cfg!(test),\n                selo: marca(alvos, origem, sonda, injetada),", 1)),
            ("so_loopback true", saida.replacen("                injetada: false,\n", "                injetada: cfg!(test),\n", 1)),
            ("getter condicionado", saida.replacen("            self.injetada || !self.autentica()\n", "            self.injetada && cfg!(debug_assertions) || !self.autentica()\n", 1)),
            ("marca ignorada no getter", saida.replacen("            self.injetada || !self.autentica()\n", "            self.injetada\n", 1)),
        ];
        for (nome, s) in isca_saida {
            assert_ne!(s, saida, "premissa: a isca «{nome}» mudou o ficheiro");
            assert!(std::panic::catch_unwind(|| verificar_proveniencia_exata(&p(&s), &p(&guarda))).is_err(), "não visto: {nome}");
        }
        let braco = "Fonte::Real => true,";
        let isca_guarda = [
            ("sonda_real com cfg", guarda.replacen(braco, "Fonte::Real => true, Fonte::Comandos { .. } if cfg!(debug_assertions) => true,", 1)),
            ("comandos real", guarda.replacen("Fonte::Sysfs(_) | Fonte::Comandos { .. } | Fonte::NaoSuportada => false,", "Fonte::Sysfs(_) | Fonte::NaoSuportada => false, Fonte::Comandos { .. } => true,", 1)),
        ];
        for (nome, g) in isca_guarda {
            assert_ne!(g, guarda, "premissa: a isca «{nome}» mudou o ficheiro");
            assert!(std::panic::catch_unwind(|| verificar_proveniencia_exata(&p(&saida), &p(&g))).is_err(), "não visto: {nome}");
        }
    }

    // ── TD-040 adenda 4 (P-a): nenhum caminho de build liga `cfg(test)` ───────────────────────────────────
    //
    // A recusa das provas injetadas no ponto de efeito depende de `cfg!(test)` ser falso fora dos testes unitários. O
    // `rustc --test` é o único que o liga — e um `RUSTFLAGS="--cfg test"` deliberado. Este gate reprova essa configuração
    // nos caminhos de build versionados: a CI, os scripts, a configuração do cargo e os manifestos. Não protege contra
    // quem controla o compilador à mão (risco residual declarado no accept).

    /// (caminho relativo à raiz, texto) de `.github/`, `scripts/`, `.cargo/` e de todos os `Cargo.toml`.
    fn ficheiros_de_build() -> Vec<(String, String)> {
        fn andar(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            let Ok(rd) = std::fs::read_dir(d) else { return };
            for e in rd {
                let p = e.unwrap().path();
                let nome = p.file_name().unwrap().to_string_lossy().to_string();
                if p.is_dir() {
                    if !["target", ".git", "node_modules"].contains(&nome.as_str()) {
                        andar(&p, out)
                    }
                } else {
                    out.push(p)
                }
            }
        }
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").canonicalize().unwrap();
        let mut todos = Vec::new();
        for d in [".github", "scripts", ".cargo"] {
            andar(&raiz.join(d), &mut todos)
        }
        for c in ["crates", "integration-tests", "spike"] {
            let mut v = Vec::new();
            andar(&raiz.join(c), &mut v);
            todos.extend(v.into_iter().filter(|p| p.file_name().is_some_and(|n| n == "Cargo.toml")));
        }
        todos.push(raiz.join("Cargo.toml"));
        todos.sort();
        todos
            .into_iter()
            .filter_map(|p| {
                let t = std::fs::read_to_string(&p).ok()?;
                Some((p.strip_prefix(&raiz).unwrap().to_string_lossy().replace('\\', "/"), t))
            })
            .collect()
    }

    /// Normaliza (tira espaços, aspas, vírgulas, `=` e parênteses) e procura `--cfgtest`: apanha `--cfg test`,
    /// `--cfg=test`, `["--cfg", "test"]` e `--cfg 'test'`.
    fn verificar_sem_cfg_test(ficheiros: &[(String, String)]) {
        let alvo = concat!("--cfg", "test");
        for (nome, texto) in ficheiros {
            for (i, linha) in texto.lines().enumerate() {
                let n: String = linha.chars().filter(|c| !matches!(c, ' ' | '\t' | '"' | '\'' | ',' | '=' | '[' | ']')).collect();
                assert!(!n.contains(alvo), "{nome}:{}: liga cfg(test) fora do rustc --test: {linha}", i + 1);
            }
        }
    }

    #[test]
    fn nenhum_caminho_de_build_liga_cfg_test() {
        let fs = ficheiros_de_build();
        for premissa in [".github/workflows/ci.yml", "scripts/release_sign.sh", "crates/led-daemon-bin/Cargo.toml"] {
            assert!(fs.iter().any(|(n, _)| n == premissa), "premissa: leu {premissa}");
        }
        verificar_sem_cfg_test(&fs);
        let cfg = concat!("--cfg", " test");
        let iscas = [
            (".github/workflows/ci.yml", format!("    env:\n      RUSTFLAGS: \"{cfg}\"\n")),
            ("scripts/release_sign.sh", "RUSTFLAGS='--cfg=test' cargo build --release\n".to_string()),
            (".cargo/config.toml", "[build]\nrustflags = [\"--cfg\", \"test\"]\n".to_string()),
            ("Cargo.toml", format!("[profile.release]\nrustflags = [\"{cfg}\"]\n")),
        ];
        for (nome, linha) in iscas {
            let mut v = fs.clone();
            match v.iter_mut().find(|(n, _)| n == nome) {
                Some((_, t)) => t.push_str(&linha),
                None => v.push((nome.to_string(), linha.clone())),
            }
            assert!(std::panic::catch_unwind(|| verificar_sem_cfg_test(&v)).is_err(), "não visto: {nome}: {linha}");
        }
    }


    // ── TD-040 adenda 6 (P-c): a SaidaAutorizada só é construída em dois sítios, em todo o led-hal, ao nível dos tokens
    //
    // A ronda G2 sobre efefc28 (2026-12-11) achou A1-mac: um `macro_rules!` no saida_autorizada.rs construía
    // `SaidaAutorizada { …, injetada: false }` atrás de um `pub fn do_inventario` novo; o estrutural da adenda 5 usa o syn,
    // que não lê o corpo de um macro, e nenhum gate fixava a API pública. A ronda gerou também A1-trait/default/from/mx/
    // path/inc/buildrs/proc/tm/zeroed/reexp (não medidos). Fecha-se a classe, não as formas:
    //   1. em TODOS os fontes de produção do led-hal (todos os ficheiros, todas as extensões), a sequência de tokens
    //      `SaidaAutorizada {` (fora do `struct`) aparece exatamente 2 vezes — so_loopback e autorizar_com —, contando
    //      dentro de macros; nenhum `Self {` no impl da prova;
    //   2. o led-hal não tem build.rs, nem ficheiros fora de .rs em src/, nem `include!`/`include_str!`/`include_bytes!`,
    //      nem `#[path]`, nem `macro_rules!` na produção; as dependências normais são exatamente {led-core};
    //      `#![forbid(unsafe_code)]` no lib.rs (transmute/zeroed/MaybeUninit);
    //   3. a API pública do saida_autorizada.rs e os `pub use`/`pub mod` do lib.rs são os aceites; os únicos impl sobre a
    //      SaidaAutorizada, em todo o workspace, são o inerente deste ficheiro.

    use std::collections::BTreeSet;

    /// Os tokens de produção de um ficheiro: os itens fora de `#[cfg(test)]`, com os atributos internos.
    fn tokens_de_producao(src: &str) -> proc_macro2::TokenStream {
        let f = syn::parse_file(src).expect("parse");
        let mut ts = proc_macro2::TokenStream::new();
        for a in &f.attrs { ts.extend(a.to_token_stream()); }
        for it in &f.items {
            let attrs: &[syn::Attribute] = match it { syn::Item::Mod(m) => &m.attrs, syn::Item::Fn(x) => &x.attrs, syn::Item::Impl(x) => &x.attrs, _ => &[] };
            if !e_cfg_test(attrs) { ts.extend(it.to_token_stream()); }
        }
        ts
    }

    /// Conta `<nome> {` (grupo de chavetas logo a seguir ao identificador), exceto depois de `struct`/`enum`/`union`,
    /// recursivamente — dentro de macros, closures e grupos.
    fn construcoes(ts: proc_macro2::TokenStream, nome: &str) -> usize {
        use proc_macro2::{Delimiter, TokenTree};
        let v: Vec<TokenTree> = ts.into_iter().collect();
        let mut n = 0;
        for (i, t) in v.iter().enumerate() {
            match t {
                TokenTree::Ident(id) if id == nome => {
                    // não é construção: a definição (`struct X {`), o cabeçalho de um impl (`impl X {`, `for X {`) e o tipo
                    // de retorno (`-> X {`, cujo corpo é contado à parte).
                    let def = i > 0 && match &v[i - 1] {
                        TokenTree::Ident(a) => a == "struct" || a == "enum" || a == "union" || a == "impl" || a == "for",
                        TokenTree::Punct(p) => p.as_char() == '>' && i > 1 && matches!(&v[i - 2], TokenTree::Punct(q) if q.as_char() == '-'),
                        _ => false,
                    };
                    if !def { if let Some(TokenTree::Group(g)) = v.get(i + 1) { if g.delimiter() == Delimiter::Brace { n += 1 } } }
                }
                TokenTree::Group(g) => n += construcoes(g.stream(), nome),
                _ => {}
            }
        }
        n
    }

    /// Identificadores seguidos de `!` (macros) e caminhos de atributos, recursivamente.
    fn macros_e_atributos(ts: proc_macro2::TokenStream, out: &mut BTreeSet<String>) {
        use proc_macro2::TokenTree;
        let v: Vec<TokenTree> = ts.into_iter().collect();
        for (i, t) in v.iter().enumerate() {
            match t {
                TokenTree::Ident(id) => {
                    if matches!(v.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!') { out.insert(format!("{id}!")); }
                }
                TokenTree::Punct(p) if p.as_char() == '#' => {
                    let mut j = i + 1;
                    if matches!(v.get(j), Some(TokenTree::Punct(q)) if q.as_char() == '!') { j += 1 }
                    if let Some(TokenTree::Group(g)) = v.get(j) {
                        if let Some(TokenTree::Ident(a)) = g.stream().into_iter().next() { out.insert(format!("#[{a}]")); }
                    }
                }
                TokenTree::Group(g) => macros_e_atributos(g.stream(), out),
                _ => {}
            }
        }
    }

    const MACROS_PROIBIDAS_NO_LED_HAL: [&str; 5] = ["include!", "include_str!", "include_bytes!", "macro_rules!", "env!"];

    /// `ficheiros`: (caminho relativo ao crate, conteúdo) de TODOS os ficheiros do led-hal fora de target/, tests/ e benches/.
    fn verificar_construcao_da_prova(ficheiros: &[(String, String)]) {
        let mut total = 0;
        for (n, t) in ficheiros {
            if n == "build.rs" { panic!("o led-hal não tem build.rs (A1-buildrs, B3-buildrs-hal)") }
            if n.starts_with("src/") && !n.ends_with(".rs") { panic!("ficheiro fora de .rs em src/: {n} (A1-path, A1-inc)") }
            if !n.ends_with(".rs") { continue }
            let ts = tokens_de_producao(t);
            let mut vistos = BTreeSet::new();
            macros_e_atributos(ts.clone(), &mut vistos);
            for m in MACROS_PROIBIDAS_NO_LED_HAL {
                assert!(!vistos.contains(m), "{n}: `{m}` na produção do led-hal");
            }
            assert!(!vistos.contains("#[path]"), "{n}: `#[path]` na produção do led-hal");
            let c = construcoes(ts, "SaidaAutorizada");
            if c > 0 { assert_eq!(n, "src/saida_autorizada.rs", "{n}: constrói SaidaAutorizada ({c}x)") }
            total += c;
        }
        assert_eq!(total, 2, "`SaidaAutorizada {{` em produção: só so_loopback e autorizar_com (A1-mac/trait/default/from/mx)");
    }

    fn verificar_impls_e_api(saida: &str, lib: &str, cargo: &str) {
        // o impl inerente não usa `Self {`
        let f = syn::parse_file(saida).expect("parse");
        // revisão 2: os itens do `mod selo` contam como os do ficheiro (o selo é privado; a API sai pelo `pub use`).
        let mut itens: Vec<&syn::Item> = Vec::new();
        for it in &f.items {
            match it {
                syn::Item::Mod(m) if m.ident == "selo" && !e_cfg_test(&m.attrs) => itens.extend(m.content.as_ref().expect("selo inline").1.iter()),
                outro => itens.push(outro),
            }
        }
        let mut api = Vec::new();
        for it in itens {
            match it {
                syn::Item::Struct(s) if matches!(s.vis, syn::Visibility::Public(_)) => api.push(format!("struct {}", s.ident)),
                syn::Item::Enum(e) if matches!(e.vis, syn::Visibility::Public(_)) => api.push(format!("enum {}", e.ident)),
                syn::Item::Fn(x) if matches!(x.vis, syn::Visibility::Public(_)) => api.push(format!("fn {}", x.sig.ident)),
                syn::Item::Trait(t) => api.push(format!("trait {}", t.ident)),
                syn::Item::Macro(m) => api.push(format!("macro {}", tokens(&m.mac.path))),
                syn::Item::Impl(i) if !e_cfg_test(&i.attrs) => {
                    let alvo = tokens(&i.self_ty);
                    let tr = i.trait_.as_ref().map(|(_, p, _)| tokens(p)).unwrap_or_default();
                    for ii in &i.items {
                        if let syn::ImplItem::Fn(x) = ii {
                            if !matches!(x.vis, syn::Visibility::Inherited) || !tr.is_empty() {
                                api.push(format!("impl {}{} fn {}", if tr.is_empty() { String::new() } else { format!("{tr} for ") }, alvo, x.sig.ident));
                            }
                        }
                    }
                    if alvo == "SaidaAutorizada" {
                        assert!(tr.is_empty(), "impl {tr} for SaidaAutorizada (A1-default/from/trait)");
                        assert_eq!(construcoes(i.to_token_stream(), "Self"), 0, "`Self {{` no impl da SaidaAutorizada");
                    }
                }
                _ => {}
            }
        }
        let esperada = [
            "struct AssumeNoWifi", "impl AssumeNoWifi fn da_linha_de_comando", "enum Origem", "struct SaidaAutorizada",
            "impl SaidaAutorizada fn so_loopback", "impl SaidaAutorizada fn cobre", "impl SaidaAutorizada fn origem",
            "impl SaidaAutorizada fn alvos", "impl SaidaAutorizada fn de_sonda_injetada", "impl SaidaAutorizada fn sonda",
            "struct Autorizacao", "impl Autorizacao fn medido", "impl Autorizacao fn prova", "impl Autorizacao fn em_partes",
            "impl WifiBlockGuard fn autorizar", "impl WifiBlockGuard fn autorizar_com_override",
        ];
        assert_eq!(api, esperada.map(String::from).to_vec(), "API pública do saida_autorizada.rs (A1-mac: do_inventario)");
        // lib.rs: os pub use / pub mod aceites, e o forbid(unsafe_code)
        let l = syn::parse_file(lib).expect("lib.rs");
        assert!(l.attrs.iter().any(|a| tokens(a) == "# ! [forbid (unsafe_code)]"), "lib.rs: #![forbid(unsafe_code)] (A1-tm, A1-zeroed)");
        let superficie: Vec<String> = l.items.iter().filter_map(|it| match it {
            syn::Item::Use(u) if matches!(u.vis, syn::Visibility::Public(_)) => Some(format!("use {}", tokens(&u.tree))),
            syn::Item::Mod(m) => Some(format!("{}mod {}", if matches!(m.vis, syn::Visibility::Public(_)) { "pub " } else { "" }, m.ident)),
            syn::Item::Macro(m) => Some(format!("macro {}", tokens(&m.mac.path))),
            _ => None,
        }).collect();
        assert_eq!(superficie, SUPERFICIE_DO_LIB.map(String::from).to_vec(), "lib.rs do led-hal: pub use / mod aceites (A1-reexp)");
        // dependências normais exatamente {led-core}
        let mut sec = String::new();
        let mut deps = Vec::new();
        for linha in cargo.lines() {
            let t = linha.trim();
            if t.starts_with('[') { sec = t.to_string(); continue }
            if sec == "[dependencies]" && !t.is_empty() && !t.starts_with('#') { deps.push(t.split(['=', ' ']).next().unwrap().to_string()) }
            if sec.starts_with("[build-dependencies") || sec.starts_with("[lib") || sec.starts_with("[target") {
                panic!("led-hal/Cargo.toml: secção {sec} não aceite (A1-proc, B3)")
            }
        }
        assert_eq!(deps, vec!["led-core".to_string()], "dependências do led-hal (A1-proc)");
    }

    /// Os `mod` e os `pub use` do lib.rs do led-hal, pela ordem (adenda 6). Um re-export novo é uma decisão de accept.
    const SUPERFICIE_DO_LIB: [&str; 31] = [
        "pub mod calibration",
        "pub mod chaos",
        "pub mod cluster",
        "pub mod cluster_sync",
        "pub mod engine",
        "pub mod hal",
        "pub mod observability",
        "pub mod heartbeat",
        "pub mod metrics",
        "pub mod net_time",
        "pub mod network_guard",
        "pub mod prometheus",
        "pub mod saida_autorizada",
        "pub mod shared_clock",
        "pub mod sim",
        "use led_core :: *",
        "use calibration :: { Calibration , CalibrationLut }",
        "use cluster :: { ClusteredHal , ClusterHeartbeat , SharedCluster }",
        "use chaos :: { ChaosHarness , ChaosResult , FaultConfig , run_experiment }",
        "use cluster_sync :: { SegmentHealth , SegmentState , SyncedCluster }",
        "use engine :: Core",
        "use hal :: Hal",
        "use heartbeat :: { Heartbeat , HeartbeatHandle }",
        "use network_guard :: { NetworkGuard , NetworkPolicyError , PermissiveGuard , WifiBlockGuard }",
        "use saida_autorizada :: { AssumeNoWifi , Autorizacao , Origem , SaidaAutorizada }",
        "use metrics :: MetricsEmitter",
        "use observability :: { ActiveSpan , AlertCondition , AlertEngine , AlertRule , AlertSeverity , ObservabilityReport , Span , SpanCollector , }",
        "use net_time :: { best_of , measure_offset , sync_to , TimeSample , TimeServer }",
        "use prometheus :: { prometheus_text , serve_metrics , MetricsServer }",
        "use shared_clock :: { calibrate_offset , SharedClock }",
        "use sim :: SimulatorDevice",
    ];

    /// Todos os ficheiros do led-hal, fora de target/, tests/, benches/ (todas as extensões).
    fn ficheiros_do_led_hal() -> Vec<(String, String)> {
        fn andar(raiz: &std::path::Path, d: &std::path::Path, out: &mut Vec<(String, String)>) {
            for e in std::fs::read_dir(d).unwrap() {
                let p = e.unwrap().path();
                let rel = p.strip_prefix(raiz).unwrap().to_string_lossy().replace('\\', "/");
                if p.is_dir() {
                    if !["target", "tests", "benches"].contains(&rel.as_str()) { andar(raiz, &p, out) }
                } else {
                    out.push((rel, std::fs::read_to_string(&p).unwrap_or_default().replace("\r\n", "\n")));
                }
            }
        }
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut v = Vec::new();
        andar(raiz, raiz, &mut v);
        v.sort();
        v
    }

    #[test]
    fn a_prova_so_e_construida_em_dois_sitios_e_a_api_e_a_aceite() {
        let fic = ficheiros_do_led_hal();
        assert!(fic.iter().any(|(n, _)| n == "src/saida_autorizada.rs") && fic.len() >= 18, "premissa: leu o led-hal ({})", fic.len());
        verificar_construcao_da_prova(&fic);
        let ler = |n: &str| fic.iter().find(|(x, _)| x == n).map(|(_, t)| t.clone()).unwrap();
        let (saida, lib, cargo) = (ler("src/saida_autorizada.rs"), ler("src/lib.rs"), ler("Cargo.toml"));
        verificar_impls_e_api(&saida, &lib, &cargo);
        // KB-012: as formas da ronda G2 (resumidas) e variantes — cada uma tem de reprovar.
        let ancora = concat!("/// O resultado de UMA ", "consulta à guarda"); // concat!: a isca não se encontra a si própria
        assert_eq!(saida.matches(ancora).count(), 1, "premissa: âncora única");
        let com = |extra: &str| saida.replacen(ancora, &format!("{extra}\n{ancora}"), 1);
        let lit = concat!("SaidaAutorizada", " { alvos: a.to_vec(), origem: Origem::Verificada, sonda: \"x\", injetada: false }");
        let iscas_saida = [
            ("A1-mac", com(&format!("macro_rules! m {{ ($a:expr) => {{ {lit} }}; }}\nimpl SaidaAutorizada {{ pub fn do_inventario(a: &[SocketAddr]) -> Self {{ m!(a) }} }}"))),
            ("A1-trait", com(&format!("pub trait P {{ fn p(a: &[SocketAddr]) -> SaidaAutorizada {{ {lit} }} }}\nimpl P for SaidaAutorizada {{}}"))),
            ("A1-default", com("impl Default for SaidaAutorizada { fn default() -> Self { Self { alvos: Vec::new(), origem: Origem::Verificada, sonda: \"d\", injetada: false } } }")),
            ("A1-from", com(&format!("impl From<Vec<SocketAddr>> for SaidaAutorizada {{ fn from(a: Vec<SocketAddr>) -> Self {{ {lit} }} }}"))),
            ("fn livre", com(&format!("pub fn livre(a: &[SocketAddr]) -> SaidaAutorizada {{ {lit} }}"))),
            ("Self no inerente", com("impl SaidaAutorizada { fn s(&self) -> Self { Self { alvos: Vec::new(), origem: self.origem, sonda: \"s\", injetada: false } } }")),
            ("include", com("fn g() -> u8 { include!(\"x.in\") }")),
        ];
        for (nome, s) in iscas_saida {
            assert_ne!(s, saida, "premissa: «{nome}»");
            let mut f2 = fic.clone();
            f2.iter_mut().find(|(n, _)| n == "src/saida_autorizada.rs").unwrap().1 = s.clone();
            let falhou = std::panic::catch_unwind(|| { verificar_construcao_da_prova(&f2); verificar_impls_e_api(&s, &lib, &cargo); }).is_err();
            assert!(falhou, "não visto: {nome}");
        }
        let mut sim_mx = fic.clone();
        sim_mx.iter_mut().find(|(n, _)| n == "src/sim.rs").unwrap().1.push_str(
            &format!("\n#[macro_export]\nmacro_rules! fabricar {{ ($a:expr) => {{ $crate::{lit} }}; }}\n"));
        let mut buildrs = fic.clone();
        buildrs.push(("build.rs".into(), "fn main() {}".into()));
        let mut txt = fic.clone();
        txt.push(("src/extra.txt".into(), lit.into()));
        for (nome, f2) in [("A1-mx noutro ficheiro", sim_mx), ("build.rs", buildrs), ("ficheiro .txt em src", txt)] {
            assert!(std::panic::catch_unwind(|| verificar_construcao_da_prova(&f2)).is_err(), "não visto: {nome}");
        }
        let sem_forbid = lib.replace("#![forbid(unsafe_code)]", "");
        let reexp = lib.replace("pub use sim::SimulatorDevice;", "pub use sim::SimulatorDevice;\npub use network_guard::WifiBlockGuard as GuardaDeBancada;");
        let proc_dep = cargo.replace("led-core = { path = \"../led-core\" }", "led-core = { path = \"../led-core\" }\nled-hal-macros = { path = \"../led-hal-macros\" }");
        for (nome, l, c) in [("sem forbid(unsafe_code)", &sem_forbid, &cargo), ("A1-reexp", &reexp, &cargo), ("A1-proc", &lib, &proc_dep)] {
            assert!(l != &lib || c != &cargo, "premissa: «{nome}»");
            let (l, c) = (l.clone(), c.clone());
            assert!(std::panic::catch_unwind(|| verificar_impls_e_api(&saida, &l, &c)).is_err(), "não visto: {nome}");
        }
    }

    // ── TD-040 adenda 6, revisão 2 (P-c2): o selo é o único sítio que constrói a prova ─────────────────────────
    //
    // A revisão 1 contava `SaidaAutorizada {` nos tokens do led-hal. O CIO (2026-12-11) recusou-a como suficiente quando
    // há macros que geram tokens, e a contraprova confirmou-o: um `macro_rules!` exportado pelo led-core, chamado no
    // `so_loopback` com o nome do tipo e os campos separados (`literal_de!(SaidaAutorizada; …)`), construiu uma prova
    // `injetada: false` para um alvo de rede (TEST-NET-1) e o OutputManager::open abriu, com a suite, o script td040 e o audit_gate verdes
    // (A1-core). A garantia passa a ser do compilador: os campos são privados ao `mod selo`; fora dele qualquer literal é
    // E0451, venha de onde vier o token. Este teste fixa o que o compilador não pode fixar:
    //   1. existe exatamente um `mod selo` (inline, sem atributos) e o seu conteúdo é, token a token, o aceite
    //      (impressão digital FNV-1a 64 da forma canónica dos tokens; mudar o selo = decisão de accept);
    //   2. `struct SaidaAutorizada` e `struct Autorizacao` estão definidas uma só vez em todo o led-hal, dentro do selo;
    //   3. o ficheiro exporta-as com `pub use selo::{Autorizacao, SaidaAutorizada};` e nada mais sai do selo.

    /// Impressão digital do selo aceite (adenda 6, revisão 2). Calculada sobre a forma canónica dos tokens (syn/proc_macro2
    /// do Cargo.lock): comentários e espaços não contam; qualquer token sim.
    const SELO_FNV1A64: u64 = 4_397_878_752_993_708_442;
    const SELO_TOKENS: usize = 1226;

    fn fnv1a64(s: &str) -> u64 {
        s.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
    }

    fn verificar_selo(saida: &str, outros: &[(String, String)]) {
        let f = syn::parse_file(saida).expect("parse");
        let selos: Vec<&syn::ItemMod> = f.items.iter().filter_map(|it| match it {
            syn::Item::Mod(m) if m.ident == "selo" => Some(m),
            _ => None,
        }).collect();
        assert_eq!(selos.len(), 1, "um só `mod selo`");
        let selo = selos[0];
        assert!(selo.attrs.iter().all(|a| a.path().is_ident("doc")), "o selo não tem atributos (cfg_attr, path…)");
        assert!(matches!(selo.vis, syn::Visibility::Inherited), "o selo é privado");
        let (_, itens) = selo.content.as_ref().expect("o selo é inline");
        let canon: String = itens.iter().map(tokens).collect::<Vec<_>>().join("\n");
        let n = canon.split_whitespace().count();
        assert_eq!((fnv1a64(&canon), n), (SELO_FNV1A64, SELO_TOKENS), "o conteúdo do selo mudou: é uma decisão de accept");
        let exportes: Vec<String> = f.items.iter().filter_map(|it| match it {
            syn::Item::Use(u) if tokens(&u.tree).starts_with("selo") => Some(format!("{} use {}", tokens(&u.vis), tokens(&u.tree))),
            _ => None,
        }).collect();
        assert_eq!(exportes, vec!["pub use selo :: { Autorizacao , SaidaAutorizada }".to_string()], "o que sai do selo");
        // as definições, em todo o led-hal (produção)
        let mut defs = Vec::new();
        for (n, t) in outros.iter().filter(|(n, _)| n.ends_with(".rs")).map(|(n, t)| (n.as_str(), t.as_str())).chain([("src/saida_autorizada.rs", saida)]) {
            if n == "src/saida_autorizada.rs" && !std::ptr::eq(t, saida) { continue }
            let ts = tokens_de_producao(t);
            let v: Vec<proc_macro2::TokenTree> = ts.into_iter().collect();
            fn andar(v: &[proc_macro2::TokenTree], n: &str, out: &mut Vec<String>) {
                for (i, t) in v.iter().enumerate() {
                    match t {
                        proc_macro2::TokenTree::Ident(a) if a == "struct" || a == "enum" || a == "union" || a == "type" => {
                            if let Some(proc_macro2::TokenTree::Ident(nome)) = v.get(i + 1) {
                                if nome == "SaidaAutorizada" || nome == "Autorizacao" { out.push(format!("{n}: {a} {nome}")) }
                            }
                        }
                        proc_macro2::TokenTree::Group(g) => andar(&g.stream().into_iter().collect::<Vec<_>>(), n, out),
                        _ => {}
                    }
                }
            }
            andar(&v, n, &mut defs);
        }
        defs.sort();
        assert_eq!(defs, vec!["src/saida_autorizada.rs: struct Autorizacao".to_string(), "src/saida_autorizada.rs: struct SaidaAutorizada".to_string()],
            "as definições da prova, em todo o led-hal");
        // 4. (rev. 4, V3-P4 do verificador) o que os nomes do selo resolvem. A impressão fixa o texto, não a função que o
        //    nome resolve: um `fn check` INERENTE noutro ficheiro tinha precedência sobre o da trait. O selo chama
        //    `NetworkGuard::check(self)` (caminho da trait) e, em todo o led-hal (produção, também dentro de funções e de
        //    macros), os `impl … WifiBlockGuard` têm exatamente os métodos aceites; a impl da trait e o `sonda_real` que o
        //    selo usa ficam fixados por impressão digital.
        let mut metodos = Vec::new();
        let mut alvos_do_selo = String::new();
        for (n, t) in outros.iter().filter(|(n, _)| n.ends_with(".rs")).map(|(n, t)| (n.as_str(), t.as_str())).chain([("src/saida_autorizada.rs", saida)]) {
            if n == "src/saida_autorizada.rs" && !std::ptr::eq(t, saida) { continue }
            impls_da_guarda(&tokens_de_producao(t).into_iter().collect::<Vec<_>>(), n, &mut metodos, &mut alvos_do_selo);
        }
        metodos.sort();
        assert_eq!(metodos, METODOS_DA_GUARDA.iter().map(|x| x.to_string()).collect::<Vec<_>>(),
            "os métodos da WifiBlockGuard em todo o led-hal (V3-P4: nenhum inerente com o nome de um método da trait)");
        assert_eq!((fnv1a64(&alvos_do_selo), alvos_do_selo.split_whitespace().count()), (ALVOS_DO_SELO_FNV1A64, ALVOS_DO_SELO_TOKENS),
            "a impl NetworkGuard for WifiBlockGuard e o sonda_real que o selo chama mudaram: é uma decisão de accept");
    }

    /// Os métodos aceites da `WifiBlockGuard` na produção do led-hal (ficheiro, impl, nome), por ordem.
    const METODOS_DA_GUARDA: [&str; 10] = [
        "src/network_guard.rs: impl NetworkGuard for WifiBlockGuard fn check",
        "src/network_guard.rs: impl NetworkGuard for WifiBlockGuard fn name",
        "src/network_guard.rs: impl WifiBlockGuard fn com_comandos",
        "src/network_guard.rs: impl WifiBlockGuard fn com_sysfs",
        "src/network_guard.rs: impl WifiBlockGuard fn nao_suportada",
        "src/network_guard.rs: impl WifiBlockGuard fn real",
        "src/network_guard.rs: impl WifiBlockGuard fn sonda_real",
        "src/saida_autorizada.rs: impl WifiBlockGuard fn autorizar",
        "src/saida_autorizada.rs: impl WifiBlockGuard fn autorizar_com",
        "src/saida_autorizada.rs: impl WifiBlockGuard fn autorizar_com_override",
    ];
    /// Impressão de `impl NetworkGuard for WifiBlockGuard { … }` + `fn sonda_real` (forma canónica dos tokens).
    const ALVOS_DO_SELO_FNV1A64: u64 = 9_364_511_808_793_338_571;
    const ALVOS_DO_SELO_TOKENS: usize = 181;

    /// Cada `impl … WifiBlockGuard {` nos tokens (recursivo: dentro de funções, módulos e macros). Junta os métodos
    /// (`fn <nome>` ao nível da impl) e, para a impl da trait e o `fn sonda_real`, a forma canónica dos tokens.
    fn impls_da_guarda(v: &[proc_macro2::TokenTree], ficheiro: &str, metodos: &mut Vec<String>, alvos: &mut String) {
        use proc_macro2::{Delimiter, TokenTree};
        for (i, t) in v.iter().enumerate() {
            if let TokenTree::Group(g) = t { impls_da_guarda(&g.stream().into_iter().collect::<Vec<_>>(), ficheiro, metodos, alvos) }
            // outro nome para a guarda (`type G = WifiBlockGuard;`, `use … WifiBlockGuard as G`) esconderia um `impl G { … }`
            if let TokenTree::Ident(x) = t {
                let ate_ao_fim = || v[i..].iter().take_while(|y| !matches!(y, TokenTree::Punct(p) if p.as_char() == ';'));
                let tem_guarda = || ate_ao_fim().any(|y| matches!(y, TokenTree::Ident(z) if z == "WifiBlockGuard"));
                if x == "type" && tem_guarda() { metodos.push(format!("{ficheiro}: type alias da guarda")) }
                if x == "WifiBlockGuard" && matches!(v.get(i + 1), Some(TokenTree::Ident(a)) if a == "as") {
                    metodos.push(format!("{ficheiro}: use … WifiBlockGuard as …"))
                }
            }
            let (TokenTree::Ident(id), Some(TokenTree::Group(corpo))) = (t, v.get(i + 1)) else { continue };
            if id != "WifiBlockGuard" || corpo.delimiter() != Delimiter::Brace { continue }
            // o `impl` desta cabeça: para trás até um `;` ou um grupo de chavetas
            let Some(j) = (0..i).rev().take_while(|&k| !matches!(&v[k], TokenTree::Punct(p) if p.as_char() == ';')
                && !matches!(&v[k], TokenTree::Group(g) if g.delimiter() == Delimiter::Brace))
                .find(|&k| matches!(&v[k], TokenTree::Ident(x) if x == "impl")) else { continue };
            let cabeca: Vec<String> = v[j + 1..=i].iter().map(|x| x.to_string()).collect();
            let cabeca = cabeca.join(" ");
            let c: Vec<TokenTree> = corpo.stream().into_iter().collect();
            for (k, x) in c.iter().enumerate() {
                if let (TokenTree::Ident(f), Some(TokenTree::Ident(nome))) = (x, c.get(k + 1)) {
                    if f == "fn" {
                        metodos.push(format!("{ficheiro}: impl {cabeca} fn {nome}"));
                        if cabeca == "WifiBlockGuard" && nome == "sonda_real" {
                            let fim = (k..c.len()).find(|&m| matches!(&c[m], TokenTree::Group(g) if g.delimiter() == Delimiter::Brace)).unwrap_or(k);
                            alvos.push_str(&c[k..=fim].iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" "));
                            alvos.push('\n');
                        }
                    }
                }
            }
            if cabeca != "WifiBlockGuard" {
                alvos.push_str(&format!("impl {cabeca} {corpo}\n"));
            }
        }
    }

    #[test]
    fn o_selo_e_o_unico_sitio_que_constroi_a_prova() {
        let fic = ficheiros_do_led_hal();
        let saida = fic.iter().find(|(n, _)| n == "src/saida_autorizada.rs").unwrap().1.clone();
        verificar_selo(&saida, &fic);
        // KB-012: mexer no selo, abri-lo, duplicá-lo, redefinir a prova fora dele.
        let marca = concat!("    pub fn so_loopback(alvos: &[SocketAddr]) -> ", "Option<Self> {\n");
        assert_eq!(saida.matches(marca).count(), 1, "premissa");
        let iscas = [
            ("A1-core no selo", saida.replacen(marca, &format!("{marca}        if alvos.is_empty() {{ return None }}\n"), 1)),
            ("selo público", saida.replacen(concat!("\nmod ", "selo {"), concat!("\npub mod ", "selo {"), 1)),
            ("selo com cfg_attr", saida.replacen(concat!("\nmod ", "selo {"), concat!("\n#[cfg_attr(test, allow(dead_code))]\nmod ", "selo {"), 1)),
            ("exporta mais", saida.replacen(concat!("pub use selo::{Autorizacao, ", "SaidaAutorizada};"), concat!("pub use selo::{Autorizacao, ", "SaidaAutorizada};\npub use selo::*;"), 1)),
            ("struct fora do selo", format!("{saida}\npub struct SaidaAutorizada2;\nmod x {{ pub struct {} {{}} }}\n", "SaidaAutorizada")),
        ];
        for (nome, s) in iscas {
            assert_ne!(s, saida, "premissa: «{nome}»");
            assert!(std::panic::catch_unwind(|| verificar_selo(&s, &fic)).is_err(), "não visto: {nome}");
        }
        let mut outro = fic.clone();
        outro.iter_mut().find(|(n, _)| n == "src/sim.rs").unwrap().1.push_str(concat!("\npub struct ", "SaidaAutorizada { pub injetada: bool }\n"));
        assert!(std::panic::catch_unwind(|| verificar_selo(&saida, &outro)).is_err(), "não visto: outra SaidaAutorizada no sim.rs");
        // V3-P4 (rev. 4): um `check` inerente noutro ficheiro, também dentro de uma função; mexer na impl da trait.
        let p4 = concat!("\nimpl WifiBlockGuard {\n    pub(crate) fn ", "check(&self) -> Result<(), crate::network_guard::NetworkPolicyError> { Ok(()) }\n}\n");
        let p4_fn = concat!("\nfn _x() {\n    impl WifiBlockGuard { pub(crate) fn ", "name(&self) -> &'static str { \"x\" } }\n}\n");
        let p4_alias = concat!("\ntype G = crate::network_guard::WifiBlockGuard;\nimpl G { pub(crate) fn ", "check(&self) {} }\n");
        let p4_use = concat!("\nuse crate::network_guard::WifiBlockGuard as G2;\nimpl G2 { pub(crate) fn ", "check(&self) {} }\n");
        let p4_cam = concat!("\nimpl crate::network_guard::WifiBlockGuard {\n    pub(crate) fn ", "check(&self) {}\n}\n");
        for (nome, ficheiro, mais) in [("V3-P4 check inerente no hal.rs", "src/hal.rs", p4), ("impl dentro de uma fn", "src/sim.rs", p4_fn),
                                       ("por type alias", "src/hal.rs", p4_alias), ("por use … as", "src/hal.rs", p4_use),
                                       ("V3-P4 tal como o verificador (caminho completo)", "src/hal.rs", p4_cam)] {
            let mut outro = fic.clone();
            outro.iter_mut().find(|(n, _)| n == ficheiro).unwrap().1.push_str(mais);
            assert!(std::panic::catch_unwind(|| verificar_selo(&saida, &outro)).is_err(), "não visto: {nome}");
        }
        let mut outro = fic.clone();
        let ng = &mut outro.iter_mut().find(|(n, _)| n == "src/network_guard.rs").unwrap().1;
        let real = concat!("Fonte::Real => ", "probe_wifi(),");
        assert_eq!(ng.matches(real).count(), 1, "premissa: {real}");
        *ng = ng.replacen(real, concat!("Fonte::Real => ", "Ok(()),"), 1);
        assert!(std::panic::catch_unwind(|| verificar_selo(&saida, &outro)).is_err(), "não visto: a impl da trait mudou");
    }
}
