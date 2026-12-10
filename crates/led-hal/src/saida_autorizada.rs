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
    /// TD-040 adenda 4 (P-a): `true` sse a guarda que emitiu NÃO mede com a sonda real (`WifiBlockGuard::sonda_real`).
    /// Privado e só escrito em `autorizar_com`/`so_loopback`: não há construtor público nem `Clone`/`Default`.
    injetada: bool,
}

impl SaidaAutorizada {
    /// **Só loopback** (Q2, P4): `Some` sse a lista não é vazia e TODOS os alvos são loopback (`127.0.0.0/8`, `::1`).
    /// Um misto, só rede, multicast, link-local ou a lista vazia → `None`.
    pub fn so_loopback(alvos: &[SocketAddr]) -> Option<Self> {
        (!alvos.is_empty() && alvos.iter().all(|a| a.ip().is_loopback()))
            .then(|| SaidaAutorizada { alvos: alvos.to_vec(), origem: Origem::SoLoopback, sonda: "nenhuma (so loopback)", injetada: false })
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
    /// TD-040 adenda 4 (P-a): `true` sse a prova foi emitida por uma `WifiBlockGuard` com sonda INJETADA. Os pontos de
    /// efeito recusam-na fora dos testes unitários do próprio crate (`cfg!(test)`), seja qual for o build. Uma prova
    /// `so_loopback` não mediu nada e dá `false`.
    pub fn de_sonda_injetada(&self) -> bool {
        self.injetada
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
        let medido = self.check();
        let origem = match (&medido, afirmado) {
            (Ok(()), _) => Some(Origem::Verificada),
            (Err(NetworkPolicyError::WifiActive { .. }), _) => None,
            (Err(NetworkPolicyError::ProbeFailed { .. }), Some(_)) => Some(Origem::Override),
            (Err(NetworkPolicyError::ProbeUnavailable { .. }), Some(_)) => Some(Origem::Override),
            (Err(NetworkPolicyError::ProbeFailed { .. }), None) => None,
            (Err(NetworkPolicyError::ProbeUnavailable { .. }), None) => None,
        };
        let injetada = !self.sonda_real();
        let prova = origem.map(|origem| SaidaAutorizada { alvos: alvos.to_vec(), origem, sonda: self.name(), injetada });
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
        let comandos = WifiBlockGuard::com_comandos(Arc::new(|| Ok(String::new())), Arc::new(|_: &str| None));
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
    //   1. `autorizar_com`: exatamente um `let injetada = !self.sonda_real();` e o literal usa o campo abreviado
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
        assert_eq!(v.lets, vec![("autorizar_com".to_string(), forma("!self.sonda_real()"))],
            "o único `let injetada` é `!self.sonda_real()` em autorizar_com (A2r)");
        let mut campos = v.campos.clone();
        campos.sort();
        assert_eq!(campos, vec![("autorizar_com".to_string(), "<abreviado>".to_string()), ("so_loopback".to_string(), "false".to_string())],
            "o campo injetada: abreviado em autorizar_com, `false` em so_loopback");
        assert_eq!(v.getter, vec![tokens(&syn::parse_str::<syn::Block>("{ self.injetada }").unwrap())],
            "de_sonda_injetada() devolve o campo e nada mais");
        assert_eq!(v.acessos, vec!["de_sonda_injetada".to_string()], "o campo injetada só é lido no getter");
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
        let lets = "let injetada = !self.sonda_real();";
        let isca_saida = [
            ("A2r debug_assertions", saida.replacen(lets, "let injetada = !self.sonda_real() && cfg!(debug_assertions);", 1)),
            ("A2r env", saida.replacen(lets, "let injetada = !self.sonda_real() && std::env::var(\"CI\").is_ok();", 1)),
            ("injetada sempre false", saida.replacen(lets, "let injetada = false;", 1)),
            ("let de novo", saida.replacen(lets, "let injetada = !self.sonda_real(); let injetada = injetada && cfg!(test);", 1)),
            ("campo com valor", saida.replacen("sonda: self.name(), injetada })", "sonda: self.name(), injetada: injetada && cfg!(test) })", 1)),
            ("so_loopback true", saida.replacen("sonda: \"nenhuma (so loopback)\", injetada: false", "sonda: \"nenhuma (so loopback)\", injetada: cfg!(test)", 1)),
            ("getter condicionado", saida.replacen("        self.injetada\n", "        self.injetada && cfg!(debug_assertions)\n", 1)),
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

}
