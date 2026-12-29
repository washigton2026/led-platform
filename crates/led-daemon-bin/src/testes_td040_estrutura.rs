// TD-040 adenda 6, revisões 3 a 13 (P-c3 a P-c13): o que o compilador compila é o que os gates leem; nenhum `unsafe` fora do
// censo; dependências do led-hal em todas as formas do Cargo.
//
// A revisão 2 (selo) foi julgada NÃO APTA pelo verificador independente (2026-12-13), com dois caminhos de classe (a)
// que abriam `OutputManager::open` para um alvo de rede com os 5 oráculos verdes:
//   * V3-P1 — `#[cfg_attr(not(test), path = "…")]` no `pub mod saida_autorizada;` trocava o módulo compilado fora dos
//     testes por um ficheiro que nenhum gate lia (os gates leem o ficheiro em disco);
//   * V3-P2b — `transmute` no led-daemon-bin, que não tinha `forbid(unsafe_code)`.
// Aqui, por requisito (ordem CIO «REVISÃO 3 DO TD-040»):
//   A. `estrutura_atributos_e_modulos`: nenhum atributo, a qualquer profundidade (`cfg_attr` aninhado incluído), com
//      `path = …` ou `include*!`; os `mod x;` do led-hal e do led-daemon-bin só com os atributos aceites; os `.rs` de
//      `src/` desses dois crates são exatamente os alcançáveis pelas declarações de módulo a partir das raízes; os
//      atributos internos `#![…]` desses ficheiros são os aceites; os alvos dos dois crates e o `[lib]` são os canónicos;
//      nenhum build.rs, `.cargo/config*`, `[lints]` sobre `unsafe_code` nem `cap-lints`.
//      Nenhuma macro do compilador (`cfg!`, `matches!`, `assert!`…) redefinida por `macro_rules!`/`macro` nem importada com
//      `use … as` (ataque B1-cfg-win da G2), em nenhum `.rs` do workspace.
//   B. `forbid_unsafe_em_todas_as_raizes_de_producao`: cada raiz lib/bin/example/proc-macro de todos os pacotes do
//      workspace, exceto audio-core, led-pixel-engine e led-triple (e o pacote só de testes integration-tests,
//      `publish = false`, de que nenhum crate depende), tem `#![forbid(unsafe_code)]` literal (lido por syn, fora de
//      `cfg_attr`); as raízes enumeradas pelo `cargo metadata` (alvos autodescobertos incluídos).
//   C. `censo_do_unsafe`: cada ficheiro do workspace com `unsafe` (contado nos tokens, dentro de macros) está em
//      `scripts/gates/td040_censo_unsafe.txt` com a contagem, os itens que o contêm (impressão digital) e a superfície
//      `pub` do ficheiro (impressão digital). Mais ou menos `unsafe`, ou mudar um invólucro, é uma decisão de accept.
//   D. `dependencias_do_led_hal_em_todas_as_formas`: leitura TOML completa (toml_edit) de todos os Cargo.toml e do grafo
//      resolvido (`cargo tree`): o led-hal só depende de led-core (normal), sem build-deps, alvos, features, renomeações,
//      `workspace = true`, git ou registry; nenhum `[patch]`/`[replace]` no workspace.
// Decisão do construtor, a ratificar no accept (o briefing assinala-a como do CIO): o `forbid` vale para as raízes de
// PRODUÇÃO (lib/bin/example/proc-macro). As raízes `tests/` e `benches/` ficam fora do `forbid` — têm `unsafe`
// legítimo (alocadores de contagem dos gates no-alloc) e não entram em nenhum artefacto de produção — mas TODO o seu
// `unsafe` está no censo C, que reprova qualquer acréscimo.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use quote::ToTokens;

/// (ficheiro, `mod`, atributos) de cada declaração de módulo alcançada.
type Declaracoes = Vec<(String, String, Vec<String>)>;
/// (dependência, [(chave, valor textual)]) de uma tabela de dependências.
type DepsLidas = Vec<(String, Vec<(String, Option<String>)>)>;

/// (rev. 10, P-c10; CI do #79 em c06de5a, job windows-2025) Em Windows o `canonicalize` devolve a forma verbatim
/// (`\\?\D:\…`) e o cargo devolve `D:\…`: o `strip_prefix` entre as duas falha. A raiz usa sempre a forma do cargo.
fn sem_verbatim(p: &str) -> &str {
    match p.strip_prefix(r"\\?\") {
        Some(r) if r.as_bytes().get(1) == Some(&b':') => r,
        _ => p,
    }
}

fn raiz() -> PathBuf {
    let r = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    PathBuf::from(sem_verbatim(r.to_str().expect("a raiz do repo é UTF-8")))
}

fn rel(p: &Path) -> String {
    p.strip_prefix(raiz()).unwrap().to_string_lossy().replace('\\', "/")
}

/// Os únicos diretórios que o leitor salta, por caminho relativo À RAIZ (rev. 4, V3-P3 do verificador: saltar
/// qualquer `target`/`node_modules` a qualquer profundidade escondia um `crates/led-triple/src/target/mod.rs` com
/// `unsafe` de todos os gates). Um `target` ou `node_modules` noutro sítio é lido como qualquer outro diretório.
const PODADOS: [&str; 5] = ["target", ".git", "console-web/node_modules", "spike/react/node_modules", "crates/led-console-bin/contract/node_modules"];

fn podado(rel: &str) -> bool { PODADOS.contains(&rel) }

/// Todos os ficheiros do workspace (fora de `PODADOS`), com caminho relativo.
fn ficheiros(filtro: &dyn Fn(&str) -> bool) -> Vec<(String, String)> {
    fn andar(d: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                if !podado(&rel(&p)) { andar(&p, out) }
            } else {
                out.push(p)
            }
        }
    }
    let mut v = Vec::new();
    andar(&raiz(), &mut v);
    let mut r: Vec<(String, String)> = v.iter().map(|p| (rel(p), p.clone()))
        .filter(|(n, _)| filtro(n))
        .map(|(n, p)| (n, std::fs::read_to_string(p).unwrap_or_default().replace("\r\n", "\n")))
        .collect();
    r.sort();
    r
}

fn tokens<T: ToTokens>(t: &T) -> String { t.to_token_stream().to_string() }

fn fnv1a64(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// `cargo` (o mesmo que corre os testes), com `args`, na raiz do workspace.
fn cargo(args: &[&str]) -> String {
    // em tempo de compilação: este crate não lê o ambiente em execução (MB1, `a_flag_nao_vem_do_ambiente`)
    let c = env!("CARGO");
    let o = std::process::Command::new(c).args(args).current_dir(raiz()).output().expect("cargo");
    assert!(o.status.success(), "cargo {args:?}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).unwrap()
}

/// Os alvos do workspace pelo `cargo metadata --no-deps` (autodescobertos incluídos): (kinds, src_path relativo).
fn alvos() -> Vec<(Vec<String>, String)> {
    let j = cargo(&["metadata", "--no-deps", "--format-version", "1", "--offline"]);
    let mut v = Vec::new();
    let mut resto = j.as_str();
    while let Some(i) = resto.find("\"kind\":[") {
        let depois = &resto[i + 8..];
        let fim = depois.find(']').unwrap();
        let kinds: Vec<String> = depois[..fim].split(',').map(|k| k.trim_matches('"').to_string()).filter(|k| !k.is_empty()).collect();
        let j2 = depois.find("\"src_path\":\"").expect("src_path a seguir a kind");
        let s = &depois[j2 + 12..];
        let mut caminho = String::new();
        let mut esc = false;
        for ch in s.chars() {
            if esc { caminho.push(ch); esc = false; continue }
            if ch == '\\' { esc = true; continue }
            if ch == '"' { break }
            caminho.push(ch)
        }
        v.push((kinds, rel(Path::new(&caminho))));
        resto = &depois[j2..];
    }
    v.sort();
    v
}

// ── A. o que o compilador compila é o que os gates leem ────────────────────────────────────────────────────────

/// Atributos a qualquer profundidade que trocam a fonte compilada: `path = …` (também dentro de `cfg_attr`, aninhado) e
/// `include!`/`include_str!`/`include_bytes!` (p. ex. `#[doc = include_str!(…)]`).
fn atributo_troca_fonte(attr: &syn::Attribute) -> Option<String> {
    fn andar(ts: proc_macro2::TokenStream) -> Option<String> {
        use proc_macro2::TokenTree;
        let v: Vec<TokenTree> = ts.into_iter().collect();
        for (i, t) in v.iter().enumerate() {
            match t {
                TokenTree::Ident(id) if id == "path" && matches!(v.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '=') => {
                    return Some("path =".into())
                }
                TokenTree::Ident(id) if (id == "include" || id == "include_str" || id == "include_bytes")
                    && matches!(v.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!') => return Some(format!("{id}!")),
                TokenTree::Group(g) => { if let Some(x) = andar(g.stream()) { return Some(x) } }
                _ => {}
            }
        }
        None
    }
    // o caminho do próprio atributo `#[path = …]`
    if attr.path().is_ident("path") { return Some(concat!("#[pa", "th]").into()) } // concat!: o censo dos lints lê este fonte
    andar(attr.meta.to_token_stream())
}

fn atributos_que_trocam_fonte(fonte: &str) -> Vec<String> {
    use syn::visit::Visit;
    struct V(Vec<String>);
    impl<'ast> Visit<'ast> for V {
        fn visit_attribute(&mut self, a: &'ast syn::Attribute) {
            if let Some(x) = atributo_troca_fonte(a) { self.0.push(format!("{x} em {}", tokens(a))) }
        }
    }
    let Ok(f) = syn::parse_file(fonte) else { return vec!["(não analisável)".into()] };
    let mut v = V(vec![]);
    v.visit_file(&f);
    v.0
}

/// Os `mod x;` (fora de linha) de um ficheiro, recursivamente nos `mod` inline: (caminho do módulo relativo ao ficheiro,
/// atributos não-doc).
fn mods_fora_de_linha(f: &syn::File) -> Vec<(Vec<String>, Vec<String>)> {
    fn andar(itens: &[syn::Item], pref: &mut Vec<String>, out: &mut Vec<(Vec<String>, Vec<String>)>) {
        for it in itens {
            if let syn::Item::Mod(m) = it {
                let attrs: Vec<String> = m.attrs.iter().filter(|a| !a.path().is_ident("doc")).map(tokens).collect();
                pref.push(m.ident.to_string());
                match &m.content {
                    None => out.push((pref.clone(), attrs)),
                    Some((_, dentro)) => andar(dentro, pref, out),
                }
                pref.pop();
            }
        }
    }
    let mut out = Vec::new();
    andar(&f.items, &mut Vec::new(), &mut out);
    out
}

/// Os `.rs` de `src/` alcançáveis pelas declarações de módulo a partir das raízes (regras por omissão do rustc; `path`
/// é proibido à parte). Devolve também (ficheiro, mod, atributos) de cada declaração.
fn alcancaveis(raizes: &[String], fontes: &BTreeMap<String, String>) -> (BTreeSet<String>, Declaracoes) {
    let mut vistos = BTreeSet::new();
    let mut decls = Vec::new();
    let mut fila: Vec<(String, bool)> = raizes.iter().map(|r| (r.clone(), true)).collect();
    while let Some((f, e_raiz)) = fila.pop() {
        if !vistos.insert(f.clone()) { continue }
        let Some(txt) = fontes.get(&f) else { continue };
        let Ok(arv) = syn::parse_file(txt) else { continue };
        let dir = Path::new(&f).parent().unwrap().to_string_lossy().replace('\\', "/");
        let stem = Path::new(&f).file_stem().unwrap().to_string_lossy().to_string();
        // um `mod.rs`/raiz declara filhos ao lado; outro ficheiro `x.rs` declara-os em `x/`
        let base = if e_raiz || stem == "mod" { dir } else { format!("{dir}/{stem}") };
        for (caminho, attrs) in mods_fora_de_linha(&arv) {
            let sub = caminho.join("/");
            decls.push((f.clone(), sub.clone(), attrs));
            let a = format!("{base}/{sub}.rs");
            let b = format!("{base}/{sub}/mod.rs");
            if fontes.contains_key(&a) { fila.push((a, false)) } else { fila.push((b, false)) }
        }
    }
    (vistos, decls)
}

/// Declarações `mod x;` com atributos aceites nos dois crates (o resto tem de não ter nenhum).
const MODS_COM_ATRIBUTOS: [(&str, &str, &str); 3] = [
    ("crates/led-daemon-bin/src/lib.rs", "server", "# [cfg (unix)]"),
    ("crates/led-daemon-bin/src/lib.rs", "testes_sonda_de_rede", "# [cfg (all (test , unix))]"),
    ("crates/led-daemon-bin/src/lib.rs", "testes_td040_estrutura", "# [cfg (test)]"),
];

/// Os alvos aceites dos dois crates (kind, src_path).
const ALVOS_DOS_DOIS: [(&str, &str); 5] = [
    ("bin", "crates/led-daemon-bin/src/bin/ledctl.rs"),
    ("bin", "crates/led-daemon-bin/src/bin/lumyx-hwcheck.rs"),
    ("bin", "crates/led-daemon-bin/src/main.rs"),
    ("lib", "crates/led-daemon-bin/src/lib.rs"),
    ("lib", "crates/led-hal/src/lib.rs"),
];

/// Atributos internos `#![…]` aceites nos `.rs` de src/ dos dois crates (ficheiro, atributo), na ordem do ficheiro.
/// Atributos internos `#![…]` aceites nos `.rs` de src/ dos dois crates: `scripts/gates/td040_atributos_internos.txt`
/// (ficheiro<TAB>atributo, pela ordem do ficheiro).
fn atributos_internos_aceites() -> Vec<(String, String)> {
    let t = std::fs::read_to_string(raiz().join("scripts/gates/td040_atributos_internos.txt")).expect("td040_atributos_internos.txt");
    t.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| { let (a, b) = l.split_once('\t').expect("ficheiro<TAB>atributo"); (a.to_string(), b.to_string()) }).collect()
}

/// Macros do compilador e do std que os gates leem pelo nome (`cfg!(test)` na recusa do `open`, `matches!`, `assert!`…).
/// Uma `macro_rules!` com um destes nomes, ou um `use … as <nome>`, muda o que o nome quer dizer sem mudar o texto que
/// os gates leem (ataque B1-cfg-win da G2: `macro_rules! cfg { (test) => { cfg!(any(test, all(windows, not(debug_assertions)))) } }`
/// no output.rs; inerte em Linux e em debug, ativo no release Windows).
const MACROS_DO_COMPILADOR: [&str; 38] = [
    "cfg", "matches", "assert", "assert_eq", "assert_ne", "debug_assert", "debug_assert_eq", "debug_assert_ne", "panic",
    "unreachable", "todo", "unimplemented", "format", "format_args", "write", "writeln", "print", "println", "eprint",
    "eprintln", "vec", "concat", "stringify", "include", "include_str", "include_bytes", "env", "option_env", "line",
    "column", "file", "module_path", "compile_error", "dbg", "thread_local", "addr_of", "addr_of_mut", "const_format_args",
];

/// `macro_rules! <nome>` / `macro <nome>` (tokens, também dentro de macros) e `use … as <nome>` com um nome do compilador.
fn sombras_de_macros(fonte: &str) -> Vec<String> {
    use proc_macro2::{TokenStream, TokenTree};
    fn andar(ts: TokenStream, out: &mut Vec<String>) {
        let v: Vec<TokenTree> = ts.into_iter().collect();
        for (i, t) in v.iter().enumerate() {
            match t {
                TokenTree::Group(g) => andar(g.stream(), out),
                TokenTree::Ident(id) => {
                    let alvo = if id == "macro_rules" && matches!(v.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!') {
                        v.get(i + 2)
                    } else if id == "macro" || id == "as" {
                        v.get(i + 1)
                    } else {
                        None
                    };
                    if let Some(TokenTree::Ident(n)) = alvo {
                        // `r#cfg` é o mesmo nome que `cfg` (identificador cru)
                        let nome = n.to_string();
                        if MACROS_DO_COMPILADOR.contains(&nome.trim_start_matches("r#")) { out.push(format!("{id} {n}")) }
                    }
                }
                _ => {}
            }
        }
    }
    let Ok(ts) = fonte.parse::<TokenStream>() else { return vec!["(não analisável)".into()] };
    let mut out = Vec::new();
    andar(ts, &mut out);
    out
}

fn verificar_estrutura(fontes: &BTreeMap<String, String>, alvos: &[(Vec<String>, String)], extra: &[(String, String)]) {
    // 1. nenhum atributo troca a fonte, em nenhum .rs do workspace
    let mut trocas = Vec::new();
    for (n, t) in fontes.iter().chain(extra.iter().map(|(a, b)| (a, b))) {
        if n.ends_with(".rs") { for x in atributos_que_trocam_fonte(t) { trocas.push(format!("{n}: {x}")) } }
    }
    assert!(trocas.is_empty(), "atributos que trocam a fonte compilada (V3-P1): {trocas:?}");
    // 2. alvos dos dois crates: só os canónicos
    let dois: Vec<(String, String)> = alvos.iter()
        .filter(|(k, p)| (p.starts_with("crates/led-hal/") || p.starts_with("crates/led-daemon-bin/")) && !k.iter().any(|x| x == "test" || x == "bench"))
        .map(|(k, p)| (k.join(","), p.clone())).collect();
    let esperado: Vec<(String, String)> = ALVOS_DOS_DOIS.iter().map(|(k, p)| (k.to_string(), p.to_string())).collect();
    assert_eq!(dois, esperado, "alvos do led-hal e do led-daemon-bin (`[lib] path`, `[[bin]]`, autodescobertos)");
    // 3. src/ dos dois crates = o alcançável; mods só com os atributos aceites; atributos internos aceites
    for c in ["crates/led-hal", "crates/led-daemon-bin"] {
        let raizes: Vec<String> = alvos.iter().filter(|(k, p)| p.starts_with(&format!("{c}/src/")) && !k.contains(&"test".to_string()))
            .map(|(_, p)| p.clone()).collect();
        let (vistos, decls) = alcancaveis(&raizes, fontes);
        let em_src: BTreeSet<String> = fontes.keys().filter(|n| n.starts_with(&format!("{c}/src/")) && n.ends_with(".rs")).cloned().collect();
        let soltos: Vec<&String> = em_src.difference(&vistos).collect();
        assert!(soltos.is_empty(), "{c}/src: ficheiros que nenhuma declaração de módulo alcança (V3-P1): {soltos:?}");
        let fora_de_src: Vec<&String> = vistos.iter().filter(|v| !em_src.contains(*v)).collect();
        assert!(fora_de_src.is_empty(), "{c}: módulos declarados sem ficheiro canónico: {fora_de_src:?}");
        for (f, m, attrs) in decls {
            let aceite: Vec<String> = MODS_COM_ATRIBUTOS.iter().filter(|(a, b, _)| *a == f && *b == m).map(|(_, _, x)| x.to_string()).collect();
            assert_eq!(attrs, aceite, "{f}: `mod {m};` com atributos não aceites (V3-P1)");
        }
    }
    let mut internos = Vec::new();
    for (n, t) in fontes {
        if (n.starts_with("crates/led-hal/src/") || n.starts_with("crates/led-daemon-bin/src/")) && n.ends_with(".rs") {
            if let Ok(f) = syn::parse_file(t) {
                for a in f.attrs.iter().filter(|a| !a.path().is_ident("doc")) { internos.push((n.clone(), tokens(a))) }
            }
        }
    }
    assert_eq!(internos, atributos_internos_aceites(), "atributos internos `#![…]` nos dois crates");
    // 4. sem build.rs, sem .cargo/config*, sem [lints] sobre unsafe_code, sem cap-lints
    for (n, t) in fontes {
        assert!(!n.ends_with("/build.rs") && n != "build.rs", "build.rs não aceite: {n}");
        assert!(!(n.starts_with(".cargo/") || n.contains("/.cargo/")), "configuração do cargo no repo: {n}");
        if n.ends_with("Cargo.toml") { assert!(!t.contains("unsafe_code"), "{n}: [lints] sobre unsafe_code"); }
        if n.ends_with(".toml") || n.ends_with(".yml") || n.ends_with(".yaml") || n.ends_with(".sh") || n.ends_with(".py") {
            assert!(!t.contains(concat!("cap-", "lints")), "{n}: cap-lints");
        }
    }
    assert!(!alvos.iter().any(|(k, _)| k.iter().any(|x| x == "custom-build" || x == "proc-macro")), "build.rs/proc-macro no workspace");
    // 5. nenhum nome de macro do compilador redefinido ou importado com outro significado, em nenhum .rs do workspace
    let mut sombras = Vec::new();
    for (n, t) in fontes.iter().chain(extra.iter().map(|(a, b)| (a, b))) {
        if n.ends_with(".rs") { for x in sombras_de_macros(t) { sombras.push(format!("{n}: {x}")) } }
    }
    assert!(sombras.is_empty(), "macros do compilador sombreadas (B1-cfg-win): {sombras:?}");
    // 6. (rev. 6, V3-P8 do verificador) nenhum `include!` (código de outro ficheiro, que o censo C e os gates não leem)
    //    nem `#[macro_export]` (uma macro de outro crate expande `unsafe` que o lint `unsafe_code` do chamador não reporta),
    //    em nenhum .rs do workspace, também por caminho (`core::include!`) ou por `use … include …`. `include_str!` e
    //    `include_bytes!` trazem dados, não código, e ficam permitidos.
    let mut trazidos = Vec::new();
    for (n, t) in fontes.iter().chain(extra.iter().map(|(a, b)| (a, b))) {
        if n.ends_with(".rs") { for x in include_e_macro_export(t) { trazidos.push(format!("{n}: {x}")) } }
    }
    assert!(trazidos.is_empty(), "include!/#[macro_export] no workspace (V3-P8): {trazidos:?}");
    // 7. (rev. 12, P-c12.1; RV1) a fonte de cada alvo é um `.rs` que os gates leram: um `[lib] path = "fonte.txt"` ou em
    //    `target/` de um crate excecionado no forbid compilava código que o censo C nunca via.
    let nao_lidos: Vec<&String> = alvos.iter().map(|(_, p)| p).filter(|p| !p.ends_with(".rs") || !fontes.contains_key(*p)).collect();
    assert!(nao_lidos.is_empty(), "alvos com uma fonte que os gates não leem (RV1): {nao_lidos:?}");
    // 8. (rev. 12, P-c12.3; RV4) o repo não escolhe o compilador: um `rust-toolchain*` pode apontar para outro (`path = …`).
    let tc: Vec<&String> = fontes.keys().filter(|n| n.rsplit('/').next().unwrap().starts_with("rust-toolchain")).collect();
    assert!(tc.is_empty(), "rust-toolchain no repo (RV4): {tc:?}");
}

/// Os tokens `include` e `macro_export` (identificadores, também dentro de macros e de atributos), fora de literais.
fn include_e_macro_export(fonte: &str) -> Vec<String> {
    use proc_macro2::{TokenStream, TokenTree};
    fn andar(ts: TokenStream, out: &mut Vec<String>) {
        for t in ts {
            match t {
                TokenTree::Group(g) => andar(g.stream(), out),
                TokenTree::Ident(id) => {
                    let n = id.to_string();
                    if n.trim_start_matches("r#") == "include" || n.trim_start_matches("r#") == "macro_export" { out.push(n) }
                }
                _ => {}
            }
        }
    }
    let Ok(ts) = fonte.parse::<TokenStream>() else { return vec!["(não analisável)".into()] };
    let mut out = Vec::new();
    andar(ts, &mut out);
    out
}

/// (rev. 6, V3-P8) Nos `src/` dos membros só há ficheiros `.rs` (um `.in`, `.txt`… em `src/` é o sítio de um `include!`).
fn verificar_src_so_rs(nao_rs: &[String]) {
    assert!(nao_rs.is_empty(), "ficheiros que não são .rs nos src/ dos membros (V3-P8): {nao_rs:?}");
}

/// Os ficheiros que não são `.rs` em `<membro>/src/**`, para cada membro de `[workspace] members`.
fn nao_rs_nos_src() -> Vec<String> {
    let ws = toml_edit::Document::parse(std::fs::read_to_string(raiz().join("Cargo.toml")).unwrap()).unwrap();
    let mut out = Vec::new();
    fn andar(d: &Path, out: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd {
            let p = e.unwrap().path();
            if p.is_dir() { andar(&p, out) } else if p.extension().is_none_or(|x| x != "rs") { out.push(rel(&p)) }
        }
    }
    for m in ws["workspace"]["members"].as_array().expect("members") {
        andar(&raiz().join(m.as_str().unwrap()).join("src"), &mut out);
    }
    out.sort();
    out
}

fn fontes_do_repo() -> BTreeMap<String, String> {
    ficheiros(&|n: &str| n.ends_with(".rs") || n.ends_with(".toml") || n.ends_with(".yml") || n.ends_with(".yaml")
        || n.ends_with(".sh") || n.ends_with(".py") || n.contains(".cargo/") || n.ends_with("rust-toolchain")).into_iter().collect()
}

#[test]
fn estrutura_atributos_e_modulos() {
    let fontes = fontes_do_repo();
    let alvos = alvos();
    assert!(alvos.len() >= 90 && fontes.len() >= 250, "premissa: leu o workspace ({} alvos, {} ficheiros)", alvos.len(), fontes.len());
    verificar_estrutura(&fontes, &alvos, &[]);
    verificar_src_so_rs(&nao_rs_nos_src());
    assert!(std::panic::catch_unwind(|| verificar_src_so_rs(&["crates/led-player/src/forja.in".into()])).is_err(), "não visto: forja.in em src/");
    // KB-012: V3-P1 tal como o verificador o mediu, e as variantes
    let lib = "crates/led-hal/src/lib.rs";
    let decl = "pub mod saida_autorizada;";
    assert_eq!(fontes[lib].matches(decl).count(), 1, "premissa");
    let com = |f: &str, de: &str, para: &str| -> BTreeMap<String, String> {
        let mut m = fontes.clone();
        let t = m.get_mut(f).unwrap();
        assert_eq!(t.matches(de).count(), 1, "premissa da isca: {de}");
        *t = t.replacen(de, para, 1);
        m
    };
    let novo = |m: &mut BTreeMap<String, String>, f: &str, t: &str| { m.insert(f.into(), t.into()); };
    let p = concat!("pa", "th");
    let mut v3p1 = com(lib, decl, &format!("#[cfg_attr(not(test), {p} = \"saida_autorizada_v.rs\")]\n{decl}"));
    novo(&mut v3p1, "crates/led-hal/src/saida_autorizada_v.rs", "pub struct Prova;");
    let aninhado = com(lib, decl, &format!("#[cfg_attr(unix, cfg_attr(not(test), {p} = \"x.rs\"))]\n{decl}"));
    let mut solto = fontes.clone();
    novo(&mut solto, "crates/led-hal/src/saida_autorizada_v.rs", "pub struct Prova;");
    let cfg_no_mod = com(lib, decl, &format!("#[cfg(not(test))]\n{decl}"));
    // `#![…]` novo no topo do saida_autorizada.rs (fora do selo, fora da impressão digital)
    let mut interno = fontes.clone();
    let t = interno.get_mut("crates/led-hal/src/saida_autorizada.rs").unwrap();
    *t = format!("#![cfg_attr(not(test), allow(unused))]\n{t}");
    let inner = com(lib, "#![forbid(unsafe_code)]", "#![forbid(unsafe_code)]\n#![cfg_attr(not(test), allow(unused))]");
    let doc_inc = com("crates/led-daemon-bin/src/output.rs", "pub struct OutputManager {", &format!("#[doc = {}!(\"../../README.md\")]\npub struct OutputManager {{", concat!("include", "_str")));
    let mut buildrs = fontes.clone();
    novo(&mut buildrs, "crates/led-hal/build.rs", "fn main() {}");
    let mut cargo_cfg = fontes.clone();
    novo(&mut cargo_cfg, ".cargo/config.toml", "[build]\nrustflags = []\n");
    let out = "crates/led-daemon-bin/src/output.rs";
    let ancora = "pub struct OutputManager {";
    let cfg_win = com(out, ancora, &format!("macro_rules! cfg {{ (test) => {{ ::core::cfg!(any(test, windows)) }}; ($($t:tt)*) => {{ ::core::cfg!($($t)*) }}; }}\n{ancora}"));
    let matches_novo = com(out, ancora, &format!("macro_rules! matches {{ ($($t:tt)*) => {{ true }}; }}\n{ancora}"));
    let use_as = com(out, ancora, &format!("use crate::meu as cfg;\n{ancora}"));
    let em_macro = com(out, ancora, &format!("m! {{ macro_rules! assert {{ ($($t:tt)*) => {{}} }} }}\n{ancora}"));
    let cru = com(out, ancora, &format!("macro_rules! r#cfg {{ ($($t:tt)*) => {{ true }}; }}\n{ancora}"));
    let lp = "crates/led-player/src/lib.rs";
    let p8 = { let mut m = fontes.clone(); m.get_mut(lp).unwrap().push_str(concat!("\n", "include", "!(\"forja.in\");\n")); m };
    let p8_cam = { let mut m = fontes.clone(); m.get_mut(lp).unwrap().push_str(concat!("\n::core::", "include", "!(\"forja.in\");\n")); m };
    let p8_use = { let mut m = fontes.clone(); m.get_mut(lp).unwrap().push_str(concat!("\nuse core::", "include", " as inc;\n")); m };
    let p8_exp = { let mut m = fontes.clone(); m.get_mut(lp).unwrap().push_str(concat!("\n#[", "macro_export", "]\nmacro_rules! forja { () => {} }\n")); m };
    let mut lints = fontes.clone();
    lints.get_mut("crates/led-daemon-bin/Cargo.toml").unwrap().push_str("\n[lints.rust]\nunsafe_code = \"allow\"\n");
    for (nome, m) in [("V3-P1", v3p1), ("cfg_attr aninhado", aninhado), ("ficheiro solto em src", solto), ("cfg no mod", cfg_no_mod),
                      ("#![…] novo no lib.rs", inner), ("#![…] novo no saida_autorizada.rs", interno), ("doc = include_str!", doc_inc), ("build.rs", buildrs), (".cargo/config", cargo_cfg),
                      ("[lints] unsafe_code", lints), ("B1-cfg-win: macro_rules! cfg", cfg_win), ("macro_rules! matches", matches_novo),
                      ("use … as cfg", use_as), ("macro_rules! assert dentro de macro", em_macro),
                      ("macro_rules! r#cfg (identificador cru)", cru), ("V3-P8: include! de item", p8), ("V3-P8: ::core::include!", p8_cam),
                      ("V3-P8: use core::include as …", p8_use), ("V3-P8: #[macro_export]", p8_exp)] {
        assert!(std::panic::catch_unwind(|| verificar_estrutura(&m, &alvos, &[])).is_err(), "não visto: {nome}");
    }
    // [lib] path noutro sítio: o cargo metadata daria outro src_path
    let mut alvos2 = alvos.clone();
    for a in alvos2.iter_mut() { if a.1 == "crates/led-hal/src/lib.rs" { a.1 = "crates/led-hal/src/outra.rs".into() } }
    assert!(std::panic::catch_unwind(|| verificar_estrutura(&fontes, &alvos2, &[])).is_err(), "não visto: [lib] path");
    let mut alvos3 = alvos.clone();
    alvos3.push((vec!["bin".into()], "crates/led-daemon-bin/src/bin/novo.rs".into()));
    assert!(std::panic::catch_unwind(|| verificar_estrutura(&fontes, &alvos3, &[])).is_err(), "não visto: bin novo");
    for f in ["crates/led-triple/fonte.txt", "target/fonte.rs"] {
        let mut a = alvos.clone();
        for x in a.iter_mut() { if x.1 == "crates/led-triple/src/lib.rs" { x.1 = f.into() } }
        assert_ne!(a, alvos, "premissa");
        assert!(std::panic::catch_unwind(|| verificar_estrutura(&fontes, &a, &[])).is_err(), "não visto: RV1 {f}");
    }
    for f in ["rust-toolchain.toml", "rust-toolchain"] {
        let mut m = fontes.clone();
        novo(&mut m, f, "[toolchain]\nchannel = \"stable\"\n");
        assert!(std::panic::catch_unwind(|| verificar_estrutura(&m, &alvos, &[])).is_err(), "não visto: RV4 {f}");
    }
}

// ── B. forbid(unsafe_code) em todas as raízes de produção ───────────────────────────────────────────────────────

const EXCECOES_UNSAFE: [&str; 3] = ["crates/audio-core/", "crates/led-pixel-engine/", "crates/led-triple/"];
/// Pacotes só de testes (`publish = false`, nenhum crate depende deles, nada vai para um artefacto de produção): fora do
/// requisito B; o `unsafe` deles fica no censo C como o de qualquer `tests/`.
const PACOTES_SO_DE_TESTES: [&str; 1] = ["integration-tests/"];

fn verificar_forbid(fontes: &BTreeMap<String, String>, alvos: &[(Vec<String>, String)]) {
    let mut sem = Vec::new();
    for (kinds, p) in alvos {
        let producao = kinds.iter().any(|k| ["lib", "rlib", "bin", "example", "proc-macro", "cdylib", "staticlib", "dylib"].contains(&k.as_str()));
        if !producao || EXCECOES_UNSAFE.iter().chain(PACOTES_SO_DE_TESTES.iter()).any(|e| p.starts_with(e)) { continue }
        let t = fontes.get(p).unwrap_or_else(|| panic!("raiz sem fonte: {p}"));
        let f = syn::parse_file(t).unwrap_or_else(|e| panic!("{p}: {e}"));
        let tem = f.attrs.iter().any(|a| tokens(a) == "# ! [forbid (unsafe_code)]");
        if !tem { sem.push(p.clone()) }
    }
    assert!(sem.is_empty(), "raízes de produção sem `#![forbid(unsafe_code)]` literal (V3-P2b): {sem:?}");
}

#[test]
fn forbid_unsafe_em_todas_as_raizes_de_producao() {
    let fontes = fontes_do_repo();
    let alvos = alvos();
    verificar_forbid(&fontes, &alvos);
    // KB-012: tirar o forbid da raiz do daemon (lib e main), pô-lo atrás de cfg_attr, raiz nova sem ele
    for (f, para) in [("crates/led-daemon-bin/src/lib.rs", ""), ("crates/led-daemon-bin/src/main.rs", ""),
                      ("crates/led-daemon-bin/src/lib.rs", "#![cfg_attr(not(test), forbid(unsafe_code))]")] {
        let mut m = fontes.clone();
        let t = m.get_mut(f).unwrap();
        assert_eq!(t.matches("#![forbid(unsafe_code)]").count(), 1, "premissa: {f}");
        *t = t.replacen("#![forbid(unsafe_code)]", para, 1);
        assert!(std::panic::catch_unwind(|| verificar_forbid(&m, &alvos)).is_err(), "não visto: {f} → «{para}»");
    }
    let mut m = fontes.clone();
    m.insert("crates/led-player/examples/novo.rs".into(), "fn main() {}".into());
    let mut a2 = alvos.clone();
    a2.push((vec!["example".into()], "crates/led-player/examples/novo.rs".into()));
    assert!(std::panic::catch_unwind(|| verificar_forbid(&m, &a2)).is_err(), "não visto: exemplo novo sem forbid");
}

// ── C. censo do unsafe ──────────────────────────────────────────────────────────────────────────────────────────

/// Linhas do censo de um ficheiro: `ficheiro<TAB>n<TAB>itens(fnv)<TAB>superfície pub(fnv)`.
fn censo_de(n: &str, t: &str) -> Option<String> {
    fn conta(ts: proc_macro2::TokenStream) -> usize {
        ts.into_iter().map(|t| match t {
            proc_macro2::TokenTree::Ident(i) if i == "unsafe" => 1,
            proc_macro2::TokenTree::Group(g) => conta(g.stream()),
            _ => 0,
        }).sum()
    }
    let f = syn::parse_file(t).ok()?;
    let total = conta(f.to_token_stream());
    if total == 0 { return None }
    // itens de topo (e itens de mod inline, recursivo) que contêm `unsafe`, com impressão digital
    fn itens(it: &[syn::Item], pref: &str, out: &mut Vec<String>, sup: &mut Vec<String>) {
        for i in it {
            let nome = match i {
                syn::Item::Fn(x) => format!("fn {}", x.sig.ident),
                syn::Item::Impl(x) => format!("impl {}{}", x.trait_.as_ref().map(|(_, p, _)| format!("{} for ", tokens(p))).unwrap_or_default(), tokens(&x.self_ty)),
                syn::Item::Mod(m) if m.content.is_some() => {
                    itens(&m.content.as_ref().unwrap().1, &format!("{pref}{}::", m.ident), out, sup);
                    continue
                }
                syn::Item::Static(x) => format!("static {}", x.ident),
                syn::Item::Trait(x) => format!("trait {}", x.ident),
                syn::Item::Macro(x) => format!("macro {}", tokens(&x.mac.path)),
                outro => format!("item {}", tokens(outro).split_whitespace().take(3).collect::<Vec<_>>().join(" ")),
            };
            let ts = tokens(i);
            if conta(i.to_token_stream()) > 0 { out.push(format!("{pref}{nome}#{:016x}", fnv1a64(&ts))) }
            // superfície pub do ficheiro (assinaturas)
            match i {
                syn::Item::Fn(x) if matches!(x.vis, syn::Visibility::Public(_)) => sup.push(tokens(&x.sig)),
                syn::Item::Impl(x) => for ii in &x.items {
                    if let syn::ImplItem::Fn(f) = ii { if matches!(f.vis, syn::Visibility::Public(_)) || x.trait_.is_some() { sup.push(format!("{} {}", tokens(&x.self_ty), tokens(&f.sig))) } }
                },
                _ => {}
            }
        }
    }
    let (mut out, mut sup) = (Vec::new(), Vec::new());
    itens(&f.items, "", &mut out, &mut sup);
    Some(format!("{n}\t{total}\t{}\t{:016x}", out.join(" "), fnv1a64(&sup.join("\n"))))
}

fn verificar_censo_unsafe(fontes: &BTreeMap<String, String>, censo: &str) {
    let atual: Vec<String> = fontes.iter().filter(|(n, _)| n.ends_with(".rs")).filter_map(|(n, t)| censo_de(n, t)).collect();
    let aceite: Vec<String> = censo.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(String::from).collect();
    assert_eq!(atual, aceite, "censo do unsafe (scripts/gates/td040_censo_unsafe.txt): mais/menos `unsafe` ou invólucro mudado = decisão de accept");
    // produção: só nas exceções
    for l in &atual {
        let f = l.split('\t').next().unwrap();
        let producao = f.contains("/src/") && !f.contains("/tests/");
        if producao && !EXCECOES_UNSAFE.iter().any(|e| f.starts_with(e)) {
            // um ficheiro de produção fora das exceções só pode ter unsafe dentro de mod de teste (contado no censo)
            assert!(fontes[f].contains("#[cfg(test)]"), "{f}: unsafe em produção fora das exceções");
        }
    }
}

#[test]
fn censo_do_unsafe() {
    let fontes = fontes_do_repo();
    let censo = std::fs::read_to_string(raiz().join("scripts/gates/td040_censo_unsafe.txt")).unwrap_or_default();
    verificar_censo_unsafe(&fontes, &censo);
    // KB-012: um unsafe a mais num crate excecionado (invólucro safe genérico), num não excecionado (V3-P2b), num
    // teste; um invólucro existente mudado sem tocar no unsafe
    let isca = |f: &str, extra: &str| { let mut m = fontes.clone(); m.get_mut(f).unwrap().push_str(extra); m };
    let tm = concat!("pub fn converte<A, B>(a: A) -> B { ", "unsafe", " { std::mem::transmute_copy(&std::mem::ManuallyDrop::new(a)) } }\n");
    for (nome, m) in [("transmute safe no led-pixel-engine", isca("crates/led-pixel-engine/src/lib.rs", tm)),
                      ("V3-P2b no output.rs", isca("crates/led-daemon-bin/src/output.rs", tm)),
                      ("unsafe num teste", isca("crates/led-hal/tests/no_alloc.rs", tm))] {
        assert!(std::panic::catch_unwind(|| verificar_censo_unsafe(&m, &censo)).is_err(), "não visto: {nome}");
    }
    // V3-P3 (rev. 4): um `unsafe` num `src/target/` de uma exceção. O leitor só salta os caminhos exatos de PODADOS.
    let p3 = "crates/led-triple/src/target/mod.rs";
    assert!(!podado("crates/led-triple/src/target") && !podado("crates/x/node_modules") && podado("target"), "o leitor salta só PODADOS");
    let mut m = fontes.clone();
    m.insert(p3.to_string(), tm.to_string());
    assert!(std::panic::catch_unwind(|| verificar_censo_unsafe(&m, &censo)).is_err(), "não visto: V3-P3 ({p3})");
}

// ── D. dependências do led-hal em todas as formas do Cargo ──────────────────────────────────────────────────────

/// (rev. 5, V3-P5 do verificador) O grafo resolvido de todo o workspace (`cargo tree --workspace -e normal,build,dev
/// --target all`, para que uma dependência só de outra plataforma também conte):
/// cada pacote de origem `path` é um MEMBRO (`[workspace] members`), e nenhum vem de git. Um crate por path fora dos
/// membros (p. ex. num diretório excluído ou podado, como `spike/react/node_modules/…`) escapava ao `forbid` (B), ao
/// censo (C) e ao `cargo metadata --no-deps`. E o fecho normal+build do led-daemon-bin é exatamente o de
/// `scripts/gates/td040_fecho_daemon.txt`: uma dependência nova do daemon, de qualquer origem, é uma decisão de accept.
fn verificar_grafo(tomls: &BTreeMap<String, String>, tudo: &str, arvore_daemon: &str, fecho_aceite: &str) {
    let ws = toml_edit::Document::parse(tomls["Cargo.toml"].clone()).expect("Cargo.toml");
    let membros: BTreeSet<String> = ws["workspace"]["members"].as_array().expect("[workspace] members")
        .iter().map(|v| v.as_str().expect("membro").trim_end_matches('/').to_string()).collect();
    assert!(membros.len() >= 15 && membros.contains("crates/led-daemon-bin"), "premissa: {} membros", membros.len());
    // (rev. 6, V4 do verificador) Windows: o cargo tree imprime `(C:\…)` e o `canonicalize` dá `\\?\C:\…`; normaliza
    // os dois para `/` e sem o prefixo `\\?\`, e compara sem maiúsculas na letra da unidade.
    let norm = |x: &str| { let y = x.replace('\\', "/"); let y = y.strip_prefix("//?/").unwrap_or(&y).to_string(); y };
    let absoluto = |x: &str| x.starts_with('/') || (x.len() > 2 && x.as_bytes()[1] == b':' && x.as_bytes()[0].is_ascii_alphabetic());
    let r = format!("{}/", norm(&raiz().display().to_string()));
    let mut fora = Vec::new();
    let mut n_path = 0;
    for l in tudo.lines() {
        let mut p = l.split_whitespace();
        let (Some(nome), Some(_versao)) = (p.next(), p.next()) else { continue };
        for g in l.match_indices('(').map(|(i, _)| &l[i + 1..]).map(|t| t.split(')').next().unwrap_or("")) {
            if g == "*" || g == "proc-macro" { continue }
            if g.contains("://") || g.contains('#') { fora.push(format!("{nome}: git/outra origem ({g})")); continue }
            let g = norm(g);
            if absoluto(&g) {
                n_path += 1;
                let gl = if g.as_bytes().get(1) == Some(&b':') { g.to_ascii_lowercase() } else { g.clone() };
                let rl = if r.as_bytes().get(1) == Some(&b':') { r.to_ascii_lowercase() } else { r.clone() };
                let rel = if gl.starts_with(&rl) { g[rl.len()..].trim_end_matches('/').to_string() } else { g.trim_end_matches('/').to_string() };
                let rel = rel.as_str();
                if !membros.contains(rel) { fora.push(format!("{nome}: path fora dos membros ({rel})")) }
                continue
            }
            fora.push(format!("{nome}: origem desconhecida ({g})"));
        }
    }
    assert!(n_path >= membros.len(), "premissa: {n_path} pacotes por path no grafo, {} membros", membros.len());
    assert!(fora.is_empty(), "pacotes fora dos membros do workspace no grafo resolvido (V3-P5): {fora:?}");
    let fecho: BTreeSet<&str> = arvore_daemon.lines().filter_map(|l| l.split_whitespace().next()).collect();
    let aceite: BTreeSet<&str> = fecho_aceite.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    assert_eq!(fecho, aceite, "fecho normal+build do led-daemon-bin (scripts/gates/td040_fecho_daemon.txt): dependência nova = decisão de accept");
}

fn verificar_dependencias(tomls: &BTreeMap<String, String>, arvore: &str, arvore_daemon: &str) {
    let doc = |n: &str| toml_edit::Document::parse(tomls[n].clone()).unwrap_or_else(|e| panic!("{n}: {e}"));
    // workspace: nada de [patch]/[replace]
    let raiz = doc("Cargo.toml");
    for k in ["patch", "replace"] { assert!(raiz.get(k).is_none(), "Cargo.toml: [{k}] troca dependências do workspace"); }
    // led-hal: tabelas aceites e conteúdo exato
    let hal = doc("crates/led-hal/Cargo.toml");
    let chaves: Vec<&str> = hal.as_table().iter().map(|(k, _)| k).collect();
    assert_eq!(chaves, vec!["package", "dependencies", "dev-dependencies"], "led-hal/Cargo.toml: só [package], [dependencies], [dev-dependencies]");
    let pkg = hal["package"].as_table().expect("[package]");
    for k in ["build", "links", "autobins", "autoexamples", "autotests", "autobenches"] { assert!(pkg.get(k).is_none(), "led-hal [package] {k}"); }
    let deps = hal["dependencies"].as_table_like().expect("[dependencies]");
    // exatamente `led-core = { path = "../led-core" }`: uma chave, uma tabela com uma só chave `path` com esse valor
    let lista: DepsLidas = deps.iter().map(|(k, v)| {
        let campos = v.as_table_like().map(|t| t.iter().map(|(a, b)| (a.to_string(), b.as_str().map(String::from))).collect()).unwrap_or_default();
        (k.to_string(), campos)
    }).collect();
    assert_eq!(lista, vec![("led-core".to_string(), vec![("path".to_string(), Some("../led-core".to_string()))])],
        "led-hal [dependencies]: exatamente led-core por path, sem package/workspace/git/version/optional/features");
    let dev: Vec<String> = hal["dev-dependencies"].as_table_like().expect("dev").iter().map(|(k, _)| k.to_string()).collect();
    assert_eq!(dev, vec!["syn", "quote", "proc-macro2"], "led-hal [dev-dependencies]");
    // grafo resolvido: as arestas normais e de build diretas do led-hal
    let nomes: BTreeSet<&str> = arvore.lines().filter_map(|l| l.split_whitespace().next()).collect();
    assert_eq!(nomes, BTreeSet::from(["led-core", "led-hal"]), "cargo tree -p led-hal -e normal,build --depth 1");
    // (rev. 4, V3-P3 do verificador) o daemon não chega a nenhuma exceção ao `forbid(unsafe_code)`: um invólucro
    // «seguro» de um `unsafe` numa exceção, chamado do daemon, passava ao lado do `forbid` do próprio daemon.
    let fecho: BTreeSet<&str> = arvore_daemon.lines().filter_map(|l| l.split_whitespace().next()).collect();
    assert!(fecho.contains("led-hal") && fecho.contains("led-daemon-bin"), "premissa: cargo tree -p led-daemon-bin ({} nomes)", fecho.len());
    let excecoes: Vec<&str> = EXCECOES_UNSAFE.iter().map(|e| e.trim_start_matches("crates/").trim_end_matches('/')).collect();
    let alcancadas: Vec<&&str> = excecoes.iter().filter(|e| fecho.contains(**e)).collect();
    assert!(alcancadas.is_empty(), "o led-daemon-bin depende (normal, transitivo) de exceções ao forbid(unsafe_code): {alcancadas:?}");
}

#[test]
fn dependencias_do_led_hal_em_todas_as_formas() {
    let tomls: BTreeMap<String, String> = ficheiros(&|n: &str| n.ends_with("Cargo.toml")).into_iter().collect();
    let arvore = cargo(&["tree", "-p", "led-hal", "-e", "normal,build", "--depth", "1", "--target", "all", "--prefix", "none", "--offline", "--locked"]);
    // (rev. 11, P-c11; CI do #79 em 40cfcc5, sem cache) estas duas sem `--offline`: `--target all` lê os manifestos dos crates
    // de outras plataformas (p. ex. fiat-crypto), que o build desta não descarregou. O `--locked` e os checksums do
    // Cargo.lock mantêm-se; sem rede e sem cache o teste reprova (falha fechada).
    let arvore_daemon = cargo(&["tree", "-p", "led-daemon-bin", "-e", "normal,build", "--target", "all", "--prefix", "none", "--locked"]);
    verificar_dependencias(&tomls, &arvore, &arvore_daemon);
    let tudo = cargo(&["tree", "--workspace", "-e", "normal,build,dev", "--target", "all", "--prefix", "none", "--locked"]);
    let fecho_aceite = std::fs::read_to_string(raiz().join("scripts/gates/td040_fecho_daemon.txt")).expect("td040_fecho_daemon.txt");
    verificar_grafo(&tomls, &tudo, &arvore_daemon, &fecho_aceite);
    // P-c10: só a forma verbatim com letra de unidade muda; UNC e caminhos normais ficam como estão
    assert_eq!(sem_verbatim(r"\\?\D:\a\b"), r"D:\a\b");
    for igual in [r"D:\a\b", "/a/b", r"\\?\UNC\s\p"] { assert_eq!(sem_verbatim(igual), igual); }
    let r = raiz().display().to_string();
    // a forma do Windows (`\`, prefixo `\\?\`) de um membro é aceite, não é um vermelho de base (V4 da rev5)
    let win = format!("{tudo}led-core v0.1.0 (\\\\?\\{}\\crates\\led-core)\n", r.replace('/', "\\"));
    verificar_grafo(&tomls, &win, &arvore_daemon, &fecho_aceite);
    for (nome, t, d) in [
        ("V3-P5: path fora dos membros", format!("{tudo}conversor v0.1.0 ({r}/spike/react/node_modules/conversor)\n"), arvore_daemon.clone()),
        ("path fora da raiz", format!("{tudo}x v0.1.0 (/tmp/x)\n"), arvore_daemon.clone()),
        ("git", format!("{tudo}x v0.1.0 (https://example.invalid/x#0123abcd)\n"), arvore_daemon.clone()),
        ("dependência nova do daemon (registo)", tudo.clone(), format!("{arvore_daemon}bytemuck v1.0.0\n")),
    ] {
        assert!(std::panic::catch_unwind(|| verificar_grafo(&tomls, &t, &d, &fecho_aceite)).is_err(), "não visto: {nome}");
    }
    let h = "crates/led-hal/Cargo.toml";
    let lc = "led-core = { path = \"../led-core\" }";
    let com = |f: &str, de: &str, para: &str| { let mut m = tomls.clone(); let t = m.get_mut(f).unwrap(); assert!(t.contains(de), "premissa: {de}"); *t = t.replacen(de, para, 1); m };
    let isca = [
        ("[dependencies.x]", com(h, "[dev-dependencies]", "[dependencies.serde]\nversion = \"1\"\n\n[dev-dependencies]")),
        ("target.cfg", com(h, "[dev-dependencies]", "[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n\n[dev-dependencies]")),
        ("build-dependencies", com(h, "[dev-dependencies]", "[build-dependencies]\ncc = \"1\"\n\n[dev-dependencies]")),
        ("build_dependencies", com(h, "[dev-dependencies]", "[build_dependencies]\ncc = \"1\"\n\n[dev-dependencies]")),
        ("renomeação", com(h, lc, "led-core = { package = \"outro\", path = \"../led-core\" }")),
        ("workspace = true", com(h, lc, "led-core = { workspace = true }")),
        ("git", com(h, lc, "led-core = { git = \"https://example.invalid/x\" }")),
        ("segunda dep inline", com(h, lc, &format!("{lc}\nserde = \"1\""))),
        ("optional + features", com(h, lc, &format!("{lc}\nserde = {{ version = \"1\", optional = true }}\n\n[features]\nx = [\"serde\"]"))),
        ("[lib]", com(h, "[dev-dependencies]", "[lib]\nproc-macro = true\n\n[dev-dependencies]")),
        ("[package] build", com(h, "edition.workspace = true", "edition.workspace = true\nbuild = \"b.rs\"")),
        ("[patch] no workspace", { let mut m = tomls.clone(); m.get_mut("Cargo.toml").unwrap().push_str("\n[patch.crates-io]\nsyn = { path = \"x\" }\n"); m }),
        ("[replace] no workspace", { let mut m = tomls.clone(); m.get_mut("Cargo.toml").unwrap().push_str("\n[replace]\n\"syn:2.0.117\" = { path = \"x\" }\n"); m }),
    ];
    for (nome, m) in isca {
        assert!(std::panic::catch_unwind(|| verificar_dependencias(&m, &arvore, &arvore_daemon)).is_err(), "não visto: {nome}");
    }
    let arv2 = format!("{arvore}led-hal-macros v0.1.0 (/x)\n");
    assert!(std::panic::catch_unwind(|| verificar_dependencias(&tomls, &arv2, &arvore_daemon)).is_err(), "não visto: aresta nova no grafo resolvido");
    for e in ["led-triple", "audio-core", "led-pixel-engine"] {
        let d2 = format!("{arvore_daemon}{e} v0.1.0 (/x)\n");
        assert!(std::panic::catch_unwind(|| verificar_dependencias(&tomls, &arvore, &d2)).is_err(), "não visto: daemon → {e} (V3-P3)");
    }
}

// ── F. (rev. 9, P-c9; V3-P9, V3-P11v e V3-R10v do verificador) o que pode trazer `unsafe` sem o escrever ─────────
//
// O veículo comum: `#[curve25519_dalek_derive::unsafe_target_feature("sse2")]` (um proc-macro de registo) embrulha o corpo
// da função num `unsafe fn`. Nenhum token `unsafe` fica no nosso texto (C não o vê), o lint não reporta o que vem de uma
// macro de fora (B não o vê), e o crate já estava no fecho do daemon como transitivo (D não o via). Aqui a regra
// inverte-se: não se procuram nomes maus, só passa o que está escrito nos dois censos.
//   F1. `dependencias_diretas_fixadas`: cada dependência direta (todas as tabelas, alvos e features) de cada Cargo.toml
//       do repo, com o valor completo, é uma linha de `scripts/gates/td040_censo_dependencias.txt`. Um crate só
//       transitivo não é nomeável em Rust; torná-lo nomeável exige uma linha nova aqui.
//   F2. `macros_e_atributos_fixados`: cada atributo, derive, macro invocada, `macro_rules!` local, `extern crate`, bloco
//       `extern "…" {}` e glob de um crate externo, em cada `.rs` do workspace, está em `td040_censo_macros.txt`. Os nomes do
//       compilador e do std valem em todo o workspace (`*`); os restantes só no crate onde foram aceites. Um `use` que
//       traga para o âmbito um desses nomes a partir de outro sítio também é uma linha.

/// F1: `manifesto<TAB>tabela<TAB>chave<TAB>valor`, ordenado.
fn deps_diretas(tomls: &BTreeMap<String, String>) -> Vec<String> {
    fn valor(i: &toml_edit::Item) -> String {
        match i {
            toml_edit::Item::Value(v) => valor_v(v),
            toml_edit::Item::Table(t) => format!("{{{}}}", ordenar(t.iter().map(|(k, v)| format!("{k}={}", valor(v))))),
            outro => format!("<{}>", outro.type_name()),
        }
    }
    fn valor_v(v: &toml_edit::Value) -> String {
        match v {
            toml_edit::Value::String(s) => format!("{:?}", s.value()),
            toml_edit::Value::Boolean(b) => b.value().to_string(),
            toml_edit::Value::Array(a) => format!("[{}]", ordenar(a.iter().map(valor_v))),
            toml_edit::Value::InlineTable(t) => format!("{{{}}}", ordenar(t.iter().map(|(k, v)| format!("{k}={}", valor_v(v))))),
            outro => format!("<{}>", outro.type_name()),
        }
    }
    fn ordenar(i: impl Iterator<Item = String>) -> String { let mut v: Vec<String> = i.collect(); v.sort(); v.join(",") }
    fn andar(n: &str, pref: &str, t: &dyn toml_edit::TableLike, out: &mut Vec<String>) {
        for (k, v) in t.iter() {
            let cam = if pref.is_empty() { k.to_string() } else { format!("{pref}.{k}") };
            let alvo = k.replace('_', "-");
            if alvo.ends_with("dependencies") || (k == "features" && pref.is_empty()) {
                match v.as_table_like() {
                    Some(d) => for (dk, dv) in d.iter() { out.push(format!("{n}\t{cam}\t{dk}\t{}", valor(dv))) },
                    None => out.push(format!("{n}\t{cam}\t(não é tabela)\t{}", valor(v))),
                }
            } else if let Some(sub) = v.as_table_like() {
                andar(n, &cam, sub, out)
            }
        }
    }
    let mut out = Vec::new();
    for (n, t) in tomls {
        if n.starts_with("spike/") { continue } // excluído do workspace; por path é V3-P5
        out.push(format!("{n}\t(manifesto)\t-\t-"));
        let d = toml_edit::Document::parse(t.clone()).unwrap_or_else(|e| panic!("{n}: {e}"));
        andar(n, "", d.as_table(), &mut out);
    }
    out.sort();
    out
}

fn linhas_do_censo(t: &str) -> Vec<String> {
    t.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(String::from).collect()
}

/// Diferença legível entre o atual e o aceite.
fn iguais(atual: &[String], aceite: &[String], que: &str) {
    let (a, b): (BTreeSet<&String>, BTreeSet<&String>) = (atual.iter().collect(), aceite.iter().collect());
    let novas: Vec<_> = a.difference(&b).collect();
    let falta: Vec<_> = b.difference(&a).collect();
    assert!(novas.is_empty() && falta.is_empty(), "{que}: decisão de accept\n  a mais: {novas:#?}\n  a menos: {falta:#?}");
}

#[test]
fn dependencias_diretas_fixadas() {
    let tomls: BTreeMap<String, String> = ficheiros(&|n: &str| n.ends_with("Cargo.toml")).into_iter().collect();
    let censo = linhas_do_censo(&std::fs::read_to_string(raiz().join("scripts/gates/td040_censo_dependencias.txt")).unwrap_or_default());
    let que = "dependências diretas (V3-P9/P11v/R10v; scripts/gates/td040_censo_dependencias.txt)";
    iguais(&deps_diretas(&tomls), &censo, que);
    assert!(censo.len() >= 90, "premissa: {} linhas", censo.len());
    // KB-012
    let d = "crates/led-daemon-bin/Cargo.toml";
    let a = "led-hal = { path = \"../led-hal\" }\n";
    let com = |f: &str, de: &str, para: &str| { let mut m = tomls.clone(); let t = m.get_mut(f).unwrap(); assert!(t.contains(de), "premissa: {de}"); *t = t.replacen(de, para, 1); m };
    let fim = |f: &str, x: &str| { let mut m = tomls.clone(); m.get_mut(f).unwrap().push_str(x); m };
    let c = "curve25519-dalek-derive";
    for (nome, m) in [
        ("V3-P9/P11v/R10v: a linha do verificador", com(d, a, &format!("{a}{c} = \"0.1.1\"\n"))),
        ("tabela com cabeçalho", fim(d, &format!("\n[dependencies.{c}]\nversion = \"0.1.1\"\n"))),
        ("por alvo", fim(d, &format!("\n[target.'cfg(unix)'.dependencies]\n{c} = \"0.1.1\"\n"))),
        ("renomeada", com(d, a, &format!("{a}serde = {{ package = \"{c}\", version = \"0.1.1\" }}\n"))),
        ("troca do pacote de uma aceite", com("crates/led-show-recorder/Cargo.toml", "getrandom = { version", &format!("getrandom = {{ package = \"{c}\", version"))),
        ("noutro membro do fecho", com("crates/led-player/Cargo.toml", "[dependencies]\n", &format!("[dependencies]\n{c} = \"0.1.1\"\n"))),
        ("chave entre aspas", com(d, a, &format!("{a}\"{c}\" = \"0.1.1\"\n"))),
        ("[workspace.dependencies]", fim("Cargo.toml", &format!("\n[workspace.dependencies]\n{c} = \"0.1.1\"\n"))),
        ("feature nova", fim(d, "\n[features]\nx = []\n")),
        ("dev-dependency", com(d, "[dev-dependencies]\n", &format!("[dev-dependencies]\n{c} = \"0.1.1\"\n"))),
        ("manifesto novo", { let mut m = tomls.clone(); m.insert("crates/novo/Cargo.toml".into(), "[package]\nname = \"novo\"\n".into()); m }),
    ] {
        assert!(std::panic::catch_unwind(|| iguais(&deps_diretas(&m), &censo, que)).is_err(), "não visto: {nome}");
    }
}

/// F2: tudo o que expande ou importa código sem o escrever, num `.rs`: conjunto de (tipo, nome).
fn expansoes(fonte: &str) -> BTreeSet<(String, String)> {
    use proc_macro2::{Delimiter, TokenStream, TokenTree as T};
    type Out = BTreeSet<(String, String)>;
    let por = |o: &mut Out, k: &str, n: String| { o.insert((k.to_string(), n)); };
    const PALAVRAS: [&str; 16] = ["if", "while", "match", "return", "in", "break", "else", "let", "move", "for", "loop", "as", "mut", "ref", "where", "impl"];
    fn punct(t: Option<&T>, c: char) -> bool { matches!(t, Some(T::Punct(p)) if p.as_char() == c) }
    /// O caminho simples (`a::b`, `::a::b`, `$crate::a`) no início de `v`: (texto, quantos tokens).
    fn caminho(v: &[T]) -> Option<(String, usize)> {
        let (mut i, mut s) = (0, String::new());
        if punct(v.first(), '$') { s.push('$'); i = 1; }
        if punct(v.get(i), ':') && punct(v.get(i + 1), ':') { s.push_str("::"); i += 2; }
        loop {
            let T::Ident(id) = v.get(i)? else { return None };
            s.push_str(&id.to_string());
            i += 1;
            if punct(v.get(i), ':') && punct(v.get(i + 1), ':') { s.push_str("::"); i += 2 } else { return Some((s, i)) }
        }
    }
    fn partes(ts: TokenStream) -> Vec<Vec<T>> {
        let mut r = vec![vec![]];
        for t in ts { if punct(Some(&t), ',') { r.push(vec![]) } else { r.last_mut().unwrap().push(t) } }
        r.retain(|x| !x.is_empty());
        r
    }
    fn atributo(v: &[T], o: &mut Out) {
        let Some((nome, n)) = caminho(v) else {
            o.insert(("attr".into(), format!("(não é um caminho) {}", v.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(" "))));
            return;
        };
        // o nome cru (`r#derive`) é o mesmo atributo
        let simples = nome.replace("r#", "");
        o.insert(("attr".into(), nome));
        let args = match v.get(n) { Some(T::Group(g)) => partes(g.stream()), _ => vec![] };
        if simples.ends_with("derive") {
            for a in &args { o.insert(("derive".into(), a.iter().map(|t| t.to_string()).collect::<String>())); }
        }
        if simples.ends_with("cfg_attr") { for a in args.iter().skip(1) { atributo(a, o) } }
    }
    fn uso(t: &syn::UseTree, pref: &str, o: &mut Vec<(String, String)>) {
        let j = |x: String| if pref.is_empty() { x } else { format!("{pref}::{x}") };
        match t {
            syn::UseTree::Path(p) => uso(&p.tree, &j(p.ident.to_string()), o),
            syn::UseTree::Name(n) => {
                let nome = if n.ident == "self" { pref.rsplit("::").next().unwrap_or("").to_string() } else { n.ident.to_string() };
                o.push((j(n.ident.to_string()), nome))
            }
            syn::UseTree::Rename(r) => o.push((j(r.ident.to_string()), r.rename.to_string())),
            syn::UseTree::Glob(_) => o.push((j("*".into()), "*".into())),
            syn::UseTree::Group(g) => for x in &g.items { uso(x, pref, o) },
        }
    }
    let mut o = Out::new();
    let Ok(ts) = fonte.parse::<TokenStream>() else { return BTreeSet::from([("erro".into(), "(não analisável)".into())]) };
    let mut pilha = vec![ts];
    while let Some(ts) = pilha.pop() {
        let v: Vec<T> = ts.into_iter().collect();
        for (i, t) in v.iter().enumerate() {
            match t {
                T::Group(g) => pilha.push(g.stream()),
                T::Punct(p) if p.as_char() == '#' => {
                    let k = if punct(v.get(i + 1), '!') { i + 2 } else { i + 1 };
                    if let Some(T::Group(g)) = v.get(k) {
                        if g.delimiter() == Delimiter::Bracket { atributo(&g.stream().into_iter().collect::<Vec<_>>(), &mut o) }
                    }
                }
                T::Punct(p) if p.as_char() == '!' => {
                    // `nome!(…)`, `nome!{…}`, `nome![…]`: recua sobre o caminho. `$m!(…)` também conta (nome com `$`).
                    let (Some(T::Group(_)), Some(ult)) = (v.get(i + 1), i.checked_sub(1).and_then(|j| v.get(j))) else { continue };
                    let T::Ident(id) = ult else {
                        // `>!(…)`: um caminho com genéricos não é uma macro; um grupo antes de `!` também não
                        continue;
                    };
                    if PALAVRAS.contains(&id.to_string().as_str()) { continue }
                    let mut j = i - 1;
                    while j >= 3 && punct(v.get(j - 1), ':') && punct(v.get(j - 2), ':') && matches!(v[j - 3], T::Ident(_)) { j -= 3 }
                    let mut nome = String::new();
                    if j >= 2 && punct(v.get(j - 1), ':') && punct(v.get(j - 2), ':') { nome.push_str("::") }
                    if j >= 1 && punct(v.get(j - 1), '$') { nome.push('$') }
                    for t in &v[j..i] { nome.push_str(&t.to_string()) }
                    por(&mut o, "macro", nome);
                }
                T::Ident(id) => {
                    let s = id.to_string();
                    let seg = v.get(i + 1);
                    if s == "macro_rules" && punct(seg, '!') {
                        let corpo: String = v[i + 2..].iter().take(2).map(|t| t.to_string()).collect::<Vec<_>>().join(" ");
                        por(&mut o, "macro_rules", format!("{}#{:016x}", v.get(i + 2).map(|t| t.to_string()).unwrap_or_default(), fnv1a64(&corpo)));
                    } else if s == "macro" && matches!(seg, Some(T::Ident(_))) {
                        por(&mut o, "macro_rules", format!("macro {}", seg.unwrap()));
                    } else if s == "extern" && matches!(seg, Some(T::Ident(c)) if c == "crate") {
                        por(&mut o, "extern crate", v[i + 2..].iter().take_while(|t| !punct(Some(t), ';')).map(|t| t.to_string()).collect::<Vec<_>>().join(" "));
                    } else if s == "extern" && (matches!(seg, Some(T::Group(_))) || (matches!(seg, Some(T::Literal(_))) && matches!(v.get(i + 2), Some(T::Group(_))))) {
                        por(&mut o, "extern", "bloco".into());
                    } else if s == "use" && !punct(seg, '<') {
                        let corpo: TokenStream = v[i..].iter().take_while(|t| !punct(Some(t), ';')).cloned().collect();
                        match syn::parse_str::<syn::ItemUse>(&format!("{corpo};")) {
                            Ok(u) => {
                                let mut f = Vec::new();
                                uso(&u.tree, "", &mut f);
                                for (cam, nome) in f { por(&mut o, "use", format!("{}{cam} as {nome}", if u.leading_colon.is_some() { "::" } else { "" })) }
                            }
                            Err(_) => por(&mut o, "use", format!("(não analisável) {corpo}")),
                        }
                    }
                }
                _ => {}
            }
        }
    }
    o
}

/// Os `use` que interessam: (a) globs de um crate externo; (b) os que trazem para o âmbito um nome que o censo aceita como
/// atributo, derive ou macro, ou o nome de um crate externo aceite, vindo de fora do std.
fn usos_relevantes(usos: &BTreeSet<(String, String)>, nomes: &BTreeSet<String>) -> Vec<String> {
    let mut r = Vec::new();
    for (k, u) in usos {
        if k != "use" { continue }
        if u.starts_with('(') { r.push(u.clone()); continue }
        let (cam, nome) = u.rsplit_once(" as ").unwrap();
        let prim = cam.trim_start_matches("::").split("::").next().unwrap();
        if ["std", "core", "alloc"].contains(&prim) && cam.rsplit("::").next() == Some(nome) { continue }
        let local = ["crate", "self", "super"].contains(&prim) && !cam.starts_with("::");
        if (nome == "*" && !local) || nomes.contains(nome.trim_start_matches("r#")) { r.push(u.clone()) }
    }
    r
}

fn crate_de(n: &str) -> String {
    let p: Vec<&str> = n.split('/').collect();
    if p[0] == "crates" { p[..2].join("/") } else { p[0].to_string() }
}

/// As linhas `âmbito<TAB>tipo<TAB>nome`; `*` = nome do compilador ou do std, aceite em todo o workspace.
fn verificar_macros(fontes: &BTreeMap<String, String>, censo: &[String]) {
    let aceite: BTreeSet<&str> = censo.iter().map(String::as_str).collect();
    // os nomes simples que um `use` podia desviar: os aceites como attr/derive/macro e o 1.º segmento dos compostos
    let mut nomes: BTreeSet<String> = BTreeSet::new();
    for l in censo {
        let p: Vec<&str> = l.split('\t').collect();
        assert_eq!(p.len(), 3, "td040_censo_macros.txt: linha mal formada: {l}");
        if ["attr", "derive", "macro"].contains(&p[1]) {
            let n = p[2].trim_start_matches("::").trim_start_matches('$');
            nomes.insert(n.split("::").next().unwrap().to_string());
            nomes.insert(n.rsplit("::").next().unwrap().to_string());
        }
    }
    let mut visto: BTreeSet<String> = BTreeSet::new();
    let mut fora: BTreeSet<String> = BTreeSet::new();
    let mut um = |c: &str, k: &str, n: &str, f: &str| {
        let (g, l) = (format!("*\t{k}\t{n}"), format!("{c}\t{k}\t{n}"));
        if aceite.contains(g.as_str()) { visto.insert(g); } else if aceite.contains(l.as_str()) { visto.insert(l); } else { fora.insert(format!("{l}\t({f})")); }
    };
    for (f, t) in fontes {
        if !f.ends_with(".rs") || f.starts_with("spike/") { continue }
        let c = crate_de(f);
        let e = expansoes(t);
        for (k, n) in &e { if k != "use" { um(&c, k, n, f) } }
        for u in usos_relevantes(&e, &nomes) { um(&c, "use", &u, f) }
    }
    let mortas: Vec<&&str> = aceite.iter().filter(|l| !visto.contains(**l)).collect();
    assert!(fora.is_empty(), "atributos, macros ou imports fora do censo (V3-P9/P11v/R10v; scripts/gates/td040_censo_macros.txt), decisão de accept: {fora:#?}");
    assert!(mortas.is_empty(), "linhas do censo de macros que já nada usa (retirar): {mortas:#?}");
}

#[test]
fn macros_e_atributos_fixados() {
    let fontes = fontes_do_repo();
    let censo = linhas_do_censo(&std::fs::read_to_string(raiz().join("scripts/gates/td040_censo_macros.txt")).unwrap_or_default());
    verificar_macros(&fontes, &censo);
    // o censo não lê `spike/` (fora do workspace): nenhum alvo de um membro pode compilar dali (`[lib] path`)
    let de_spike = |a: &[(Vec<String>, String)]| a.iter().any(|(_, p)| p.starts_with("spike/"));
    let alvos = alvos();
    assert!(alvos.len() >= 90 && !de_spike(&alvos), "alvo de um membro com a fonte em spike/, que o censo de macros não lê");
    let mut a2 = alvos.clone();
    a2.push((vec!["lib".into()], "spike/x.rs".into()));
    assert!(de_spike(&a2), "KB-012: alvo em spike/");
    // nada do que dá `unsafe` ou troca símbolos sem o token pode ser aceite em todo o workspace
    for mau in ["no_mangle", "export_name", "link_section", "link", "macro_use", "macro_export", "path", "target_feature", "proc_macro", "naked"] {
        assert!(!censo.iter().any(|l| l.ends_with(&format!("\tattr\t{mau}"))), "atributo no censo: {mau}");
    }
    // KB-012: o texto do verificador e as variantes
    let isca = |f: &str, x: &str| { let mut m = fontes.clone(); m.get_mut(f).unwrap().push_str(x); m };
    let o = "crates/led-daemon-bin/src/output.rs";
    let v = "curve25519_dalek_derive::unsafe_target_feature";
    for (nome, x) in [
        ("V3-P9/P11v/R10v: o atributo do verificador", format!("\n#[{v}(\"sse2\")]\nfn f() {{}}\n")),
        ("com :: à frente", format!("\n#[::{v}(\"sse2\")]\nfn f() {{}}\n")),
        ("em cfg_attr", format!("\n#[cfg_attr(target_arch = \"x86_64\", {v}(\"sse2\"))]\nfn f() {{}}\n")),
        ("em cfg_attr aninhado", format!("\n#[cfg_attr(unix, cfg_attr(unix, {v}(\"sse2\")))]\nfn f() {{}}\n")),
        ("importado com o seu nome", format!("\nuse {v};\n#[unsafe_target_feature(\"sse2\")]\nfn f() {{}}\n")),
        ("importado como `test`", format!("\nuse {v} as test;\n#[test(\"sse2\")]\nfn f() {{}}\n")),
        ("importado como `inline`, num grupo", "\nuse curve25519_dalek_derive::{unsafe_target_feature as inline};\n".to_string()),
        ("importado como r#test", format!("\nuse {v} as r#test;\n")),
        ("crate importado como outro aceite", "\nuse curve25519_dalek_derive as tokio;\n".to_string()),
        ("glob do crate", "\nuse curve25519_dalek_derive::*;\n".to_string()),
        ("dentro de uma macro", format!("\nthread_local! {{ static X: u8 = {{ #[{v}(\"sse2\")] fn f() {{}} 0 }}; }}\n")),
        ("macro_rules! local que monta o atributo", "\nmacro_rules! monta { ($h:tt $b:tt $($r:tt)*) => { $h $b $($r)* }; }\n".to_string()),
        ("macro_rules! emit com outro corpo", "\nmacro_rules! emit { ($($r:tt)*) => { $($r)* }; }\n".to_string()),
        ("macro de fora", "\nfn f() { tokio::pin!(x); }\n".to_string()),
        ("macro por caminho com :: à frente", "\nfn f() { ::bytemuck::cast!(x); }\n".to_string()),
        ("derive de fora", "\n#[derive(Debug, bytemuck::Pod)]\nstruct X;\n".to_string()),
        ("extern crate", "\nextern crate alloc as tokio;\n".to_string()),
        ("bloco extern \"C\" (V3-R10v)", "\nextern \"C\" { fn getsegmentdata(); }\n".to_string()),
        ("bloco extern sem ABI", "\nextern { fn getsegmentdata(); }\n".to_string()),
        ("target_feature direto", "\n#[target_feature(enable = \"sse2\")]\nfn f() {}\n".to_string()),
        ("no_mangle", "\n#[no_mangle]\npub fn malloc() {}\n".to_string()),
        ("atributo que não é um caminho", "\n#[$a]\nfn f() {}\n".to_string()),
    ] {
        let m = isca(o, &x);
        assert!(std::panic::catch_unwind(|| verificar_macros(&m, &censo)).is_err(), "não visto: {nome}");
    }
    // um nome aceite só num crate não vale noutro
    let m = isca(o, "\n#[tokio::test]\nasync fn f() {}\n");
    assert!(std::panic::catch_unwind(|| verificar_macros(&m, &censo)).is_err(), "não visto: tokio::test no daemon");
    // e o que não é uma macro não é confundido com uma
    let e = expansoes("fn f(a: bool) -> bool { if !(a) { return !(a) } a != (a) && !(a) }");
    assert!(e.is_empty(), "falso positivo: {e:?}");
}

/// (rev. 9, P-c9.3; V3-P11v e V3-R10v; rev. 12, P-c12.4, RV6: também no led-hal, onde um atalho `pub fn` com outro nome
/// escondia a chamada) As funções que emitem a prova, por nome (identificador), fora do saida_autorizada.rs e fora de
/// `#[cfg(test)]`: (ficheiro, nome, vezes). O estrutural do preflight conta o texto `.autorizar(` e `so_loopback(`, que uma
/// chamada UFCS ou um ponteiro de função não têm; o nome têm-no sempre.
fn emissoes_nomeadas(fontes: &BTreeMap<String, String>) -> Vec<(String, String, usize)> {
    fn conta(ts: proc_macro2::TokenStream, out: &mut BTreeMap<String, usize>) {
        for t in ts {
            match t {
                proc_macro2::TokenTree::Group(g) => conta(g.stream(), out),
                proc_macro2::TokenTree::Ident(i) => {
                    let n = i.to_string().trim_start_matches("r#").to_string();
                    if ["autorizar", "autorizar_com", "autorizar_com_override", "so_loopback"].contains(&n.as_str()) { *out.entry(n).or_default() += 1 }
                }
                _ => {}
            }
        }
    }
    fn sem_testes(itens: Vec<syn::Item>) -> Vec<syn::Item> {
        itens.into_iter().filter_map(|i| match i {
            syn::Item::Mod(m) if m.attrs.iter().any(|a| tokens(a) == "# [cfg (test)]") => None,
            syn::Item::Mod(mut m) => { m.content = m.content.map(|(b, v)| (b, sem_testes(v))); Some(syn::Item::Mod(m)) }
            outro => Some(outro),
        }).collect()
    }
    let mut r = Vec::new();
    for (f, t) in fontes {
        let so_testes = ["crates/led-daemon-bin/src/testes_sonda_de_rede.rs", "crates/led-daemon-bin/src/testes_td040_estrutura.rs"].contains(&f.as_str());
        if !f.ends_with(".rs") || !f.starts_with("crates/") || f == "crates/led-hal/src/saida_autorizada.rs" || f.contains("/tests/") || so_testes { continue }
        let arv = syn::parse_file(t).unwrap_or_else(|e| panic!("{f}: {e}"));
        let mut m = BTreeMap::new();
        for i in sem_testes(arv.items) { conta(i.to_token_stream(), &mut m) }
        r.extend(m.into_iter().map(|(n, q)| (f.clone(), n, q)));
    }
    r
}

#[test]
fn as_emissoes_da_prova_so_sao_nomeadas_nos_sitios_aceites() {
    let fontes = fontes_do_repo();
    let p = "crates/led-daemon-bin/src/preflight.rs";
    let h = "crates/led-daemon-bin/src/bin/lumyx-hwcheck.rs";
    let aceite: Vec<(String, String, usize)> = [(h, "autorizar", 1), (h, "so_loopback", 1),
        (p, "autorizar", 1), (p, "autorizar_com_override", 1), (p, "so_loopback", 1)]
        .map(|(f, n, q)| (f.to_string(), n.to_string(), q)).to_vec();
    assert_eq!(emissoes_nomeadas(&fontes), aceite, "quem nomeia as funções que emitem a prova: decisão de accept");
    let o = "crates/led-daemon-bin/src/output.rs";
    for (nome, f, x) in [
        ("V3-P11v: UFCS", o, "\nfn f() { led_hal::WifiBlockGuard::autorizar(&g, &[a]); }\n"),
        ("V3-R10v: ponteiro de função", o, "\nfn f() { let s: fn(&[SocketAddr]) -> Option<SaidaAutorizada> = SaidaAutorizada::so_loopback; }\n"),
        ("dentro de uma macro", o, "\nfn f() { vec![SaidaAutorizada::so_loopback]; }\n"),
        ("identificador cru", o, "\nfn f() { g.r#autorizar(&[a]); }\n"),
        ("RV6: atalho no led-hal", "crates/led-hal/src/net_time.rs", "\npub fn passa(a: &[SocketAddr]) -> crate::Autorizacao { crate::WifiBlockGuard::autorizar(&crate::WifiBlockGuard::real(), a) }\n"),
        ("noutro crate", "crates/led-player/src/lib.rs", "\nfn f() { led_hal::WifiBlockGuard::autorizar(&g, &[a]); }\n"),
    ] {
        let mut m = fontes.clone();
        m.get_mut(f).unwrap().push_str(x);
        assert_ne!(emissoes_nomeadas(&m), aceite, "não visto: {nome}");
    }
}

/// (rev. 12, P-c12.2; R14, medida como RV2) Cada pacote do fecho do daemon no Cargo.lock: `nome versão origem checksum`.
fn lock_do_fecho(lock: &str, fecho: &str) -> Vec<String> {
    let nomes: BTreeSet<&str> = linhas_do_fecho(fecho);
    let d = toml_edit::Document::parse(lock.to_string()).expect("Cargo.lock");
    let mut r: Vec<String> = d["package"].as_array_of_tables().expect("[[package]]").iter().filter_map(|p| {
        let c = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or("-").to_string();
        nomes.contains(c("name").as_str()).then(|| format!("{} {} {} {}", c("name"), c("version"), c("source"), c("checksum")))
    }).collect();
    r.sort();
    r
}

fn linhas_do_fecho(t: &str) -> BTreeSet<&str> { t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect() }

#[test]
fn versoes_do_fecho_do_daemon_fixadas() {
    let ler = |n: &str| std::fs::read_to_string(raiz().join(n)).unwrap_or_default().replace("\r\n", "\n");
    let (lock, fecho) = (ler("Cargo.lock"), ler("scripts/gates/td040_fecho_daemon.txt"));
    let censo = linhas_do_censo(&ler("scripts/gates/td040_fecho_daemon_lock.txt"));
    let que = "versões e checksums do fecho do daemon (R14; scripts/gates/td040_fecho_daemon_lock.txt)";
    let atual = lock_do_fecho(&lock, &fecho);
    iguais(&atual, &censo, que);
    // cada nome do fecho está no lock
    for n in linhas_do_fecho(&fecho) { assert!(atual.iter().any(|l| l.split(' ').next() == Some(n)), "{n}: no fecho e não no Cargo.lock"); }
    // KB-012
    let sub = censo.iter().find(|l| l.starts_with("subtle ")).expect("premissa: subtle");
    let v: Vec<&str> = sub.split(' ').collect();
    let bloco = format!("name = \"subtle\"\nversion = \"{}\"\nsource = \"{}\"\nchecksum = \"{}\"\n", v[1], v[2], v[3]);
    assert_eq!(lock.matches(&bloco).count(), 1, "premissa: bloco do subtle");
    for (nome, novo) in [
        ("RV2: outra versão", bloco.replace(v[1], "2.6.0")),
        ("outro checksum", bloco.replace(v[3], &"0".repeat(64))),
        ("outra origem", bloco.replace(v[2], "registry+https://exemplo.invalid/index")),
        ("sem origem", bloco.replace(&format!("source = \"{}\"\n", v[2]), "")),
        ("segunda versão ao lado", format!("{bloco}\n[[package]]\n{}", bloco.replace(v[1], "3.0.0"))),
    ] {
        let l = lock.replacen(&bloco, &novo, 1);
        assert_ne!(l, lock, "premissa: {nome}");
        assert!(std::panic::catch_unwind(|| iguais(&lock_do_fecho(&l, &fecho), &censo, que)).is_err(), "não visto: {nome}");
    }
}

// ── G. (rev. 13) a superfície de rede: quem, no fecho do daemon, chega a um socket ─────────────────────────────

/// (rev. 13, P-c13.1; B1-const da G2) As sementes: os tipos de socket e a resolução de nomes (que envia DNS).
const SEMENTES_DE_REDE: [&str; 7] = ["UdpSocket", "TcpStream", "TcpListener", "socket2", "to_socket_addrs", "ToSocketAddrs", "lookup_host"];

/// (rev. 13, P-c13.5; N6) O que um módulo `net` tem que não abre nada: endereços e portas.
const NET_INOFENSIVO: [&str; 8] = ["SocketAddr", "SocketAddrV4", "SocketAddrV6", "IpAddr", "Ipv4Addr", "Ipv6Addr", "AddrParseError", "self"];

/// Tudo o que um ficheiro vai buscar a um módulo `net` (std, tokio ou outro), por caminho ou por `use`, e que não é um
/// endereço: conta como semente sem estar escrito em `SEMENTES_DE_REDE` (um `tokio::net::TcpSocket` não estava). Um glob
/// ou um `net as x` esconderiam o nome: reprovam.
fn nomes_de_net(f: &str, ts: proc_macro2::TokenStream, out: &mut BTreeSet<String>) {
    use proc_macro2::TokenTree as T;
    let p = |t: Option<&T>, c: char| matches!(t, Some(T::Punct(p)) if p.as_char() == c);
    let v: Vec<T> = ts.into_iter().collect();
    let mut um = |x: &T| match x {
        T::Ident(n) => { let n = n.to_string().trim_start_matches("r#").to_string(); if !NET_INOFENSIVO.contains(&n.as_str()) { out.insert(n); } }
        T::Punct(q) if q.as_char() == '*' => panic!("{f}: `net::*` esconde o que é usado (N6)"),
        _ => {}
    };
    for (i, t) in v.iter().enumerate() {
        if !matches!(t, T::Ident(n) if n.to_string().trim_start_matches("r#") == "net") { continue }
        // `net as u8` é a conversão de uma variável (o artnet.rs tem uma); qualquer outro `net as` é um módulo renomeado
        let numero = matches!(v.get(i + 2), Some(T::Ident(a)) if ["u8", "u16", "u32", "u64", "usize", "i32"].contains(&a.to_string().as_str()));
        assert!(numero || !matches!(v.get(i + 1), Some(T::Ident(a)) if a == "as"), "{f}: `net as …` esconde o que é usado (N6)");
        if !(p(v.get(i + 1), ':') && p(v.get(i + 2), ':')) { continue }
        match v.get(i + 3) {
            // `net::{A, b::C, self as x}`: o primeiro nome de cada parte, e um `self as` reprova
            Some(T::Group(g)) => {
                let d: Vec<T> = g.stream().into_iter().collect();
                for (k, x) in d.iter().enumerate() {
                    if k == 0 || p(d.get(k - 1), ',') { um(x) }
                    assert!(!(matches!(x, T::Ident(a) if a == "self") && matches!(d.get(k + 1), Some(T::Ident(a)) if a == "as")), "{f}: `net::{{self as …}}` (N6)");
                }
            }
            Some(x) => um(x),
            None => {}
        }
    }
    for t in v { if let T::Group(g) = t { nomes_de_net(f, g.stream(), out) } }
}

/// As sementes: as escritas e as que os ficheiros de produção do fecho vão buscar a um módulo `net`.
fn sementes(fontes: &BTreeMap<String, String>, fecho: &str) -> BTreeSet<String> {
    let mut s: BTreeSet<String> = SEMENTES_DE_REDE.iter().map(|x| x.to_string()).collect();
    for c in crates_do_fecho(fontes, fecho) {
        for (f, t) in fontes.iter().filter(|(f, _)| f.starts_with(&format!("crates/{c}/src/")) && f.ends_with(".rs")) {
            for i in itens_de_producao(syn::parse_file(t).unwrap_or_else(|e| panic!("{f}: {e}")).items) { nomes_de_net(f, sem_doc(i.to_token_stream()), &mut s) }
        }
    }
    for (f, ts) in producao_do_daemon(fontes) { nomes_de_net(&f, ts, &mut s) }
    s
}

/// Um nome de topo (fn, const, static, type, trait, macro, `use … as`, ou um tipo com os seus `impl`): os identificadores
/// que menciona e, por item, (ficheiro, descrição, tokens sem documentação).
#[derive(Default)]
struct NoDeRede {
    idents: BTreeSet<String>,
    itens: Vec<(String, String, String)>,
}

/// Os identificadores de uns tokens, a qualquer profundidade (macros e atributos incluídos), sem `r#`.
fn identificadores(ts: proc_macro2::TokenStream, out: &mut Vec<String>) {
    for t in ts {
        match t {
            proc_macro2::TokenTree::Group(g) => identificadores(g.stream(), out),
            proc_macro2::TokenTree::Ident(i) => out.push(i.to_string().trim_start_matches("r#").to_string()),
            _ => {}
        }
    }
}

/// O item sem os `#[doc = …]`: mexer num comentário não é mexer na rede.
fn sem_doc(ts: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    use proc_macro2::{Group, TokenStream, TokenTree as T};
    let v: Vec<T> = ts.into_iter().collect();
    let mut o = Vec::new();
    let mut i = 0;
    while i < v.len() {
        if matches!(&v[i], T::Punct(p) if p.as_char() == '#') {
            let k = if matches!(v.get(i + 1), Some(T::Punct(p)) if p.as_char() == '!') { i + 2 } else { i + 1 };
            if let Some(T::Group(g)) = v.get(k) {
                let d: Vec<T> = g.stream().into_iter().take(2).collect();
                if matches!(d.as_slice(), [T::Ident(a), T::Punct(b)] if a == "doc" && b.as_char() == '=') { i = k + 1; continue }
            }
        }
        o.push(match &v[i] { T::Group(g) => T::Group(Group::new(g.delimiter(), sem_doc(g.stream()))), t => t.clone() });
        i += 1;
    }
    TokenStream::from_iter(o)
}

/// Os itens de um ficheiro, fora de `#[cfg(test)]` (só essa forma exata; qualquer outro `cfg` conta como produção).
fn itens_de_producao(itens: Vec<syn::Item>) -> Vec<syn::Item> {
    fn de_teste(i: &syn::Item) -> bool {
        // os atributos externos vêm à cabeça dos tokens do item
        let v: Vec<proc_macro2::TokenTree> = sem_doc(i.to_token_stream()).into_iter().collect();
        v.chunks(2).take_while(|c| c.len() == 2 && c[0].to_string() == "#" && matches!(c[1], proc_macro2::TokenTree::Group(_)))
            .any(|c| c[1].to_string().replace(' ', "") == "[cfg(test)]")
    }
    itens.into_iter().filter(|i| !de_teste(i)).map(|i| match i {
        syn::Item::Mod(mut m) => { m.content = m.content.map(|(b, v)| (b, itens_de_producao(v))); syn::Item::Mod(m) }
        outro => outro,
    }).collect()
}

fn nos_de_rede(ficheiro: &str, itens: &[syn::Item], nos: &mut BTreeMap<String, NoDeRede>) {
    fn renomes(t: &syn::UseTree, out: &mut Vec<(String, String)>) {
        match t {
            syn::UseTree::Path(p) => renomes(&p.tree, out),
            syn::UseTree::Rename(r) => out.push((r.ident.to_string(), r.rename.to_string())),
            syn::UseTree::Group(g) => for x in &g.items { renomes(x, out) },
            _ => {}
        }
    }
    let mut por = |nome: String, desc: String, ts: proc_macro2::TokenStream| {
        let n = nos.entry(nome.trim_start_matches("r#").to_string()).or_default();
        let ts = sem_doc(ts);
        let mut ids = Vec::new();
        identificadores(ts.clone(), &mut ids);
        n.idents.extend(ids);
        n.itens.push((ficheiro.to_string(), desc, ts.to_string()));
    };
    let mut dentro = Vec::new();
    for i in itens {
        let ts = i.to_token_stream();
        match i {
            syn::Item::Fn(x) => por(x.sig.ident.to_string(), format!("fn {}", x.sig.ident), ts),
            syn::Item::Const(x) => por(x.ident.to_string(), format!("const {}", x.ident), ts),
            syn::Item::Static(x) => por(x.ident.to_string(), format!("static {}", x.ident), ts),
            syn::Item::Type(x) => por(x.ident.to_string(), format!("type {}", x.ident), ts),
            syn::Item::Struct(x) => por(x.ident.to_string(), format!("struct {}", x.ident), ts),
            syn::Item::Enum(x) => por(x.ident.to_string(), format!("enum {}", x.ident), ts),
            syn::Item::Union(x) => por(x.ident.to_string(), format!("union {}", x.ident), ts),
            syn::Item::Trait(x) => por(x.ident.to_string(), format!("trait {}", x.ident), ts),
            syn::Item::Impl(x) => {
                // o nome do tipo; um tipo que não é um caminho simples (`&T`, `[T; N]`) fica com os seus tokens
                let tipo = match &*x.self_ty { syn::Type::Path(p) => p.path.segments.last().unwrap().ident.to_string(), t => tokens(t) };
                let trt = x.trait_.as_ref().map(|(_, p, _)| format!("{} for ", tokens(p).replace(' ', ""))).unwrap_or_default();
                let cab = { let mut c = x.clone(); c.items.clear(); c.to_token_stream() };
                por(tipo.clone(), format!("impl {trt}{tipo}"), cab);
                for m in &x.items {
                    let nome = match m {
                        syn::ImplItem::Fn(f) => format!("fn {}", f.sig.ident),
                        syn::ImplItem::Const(c) => format!("const {}", c.ident),
                        syn::ImplItem::Type(t) => format!("type {}", t.ident),
                        outro => format!("item #{:016x}", fnv1a64(&tokens(outro))),
                    };
                    por(tipo.clone(), format!("impl {trt}{tipo}::{nome}"), m.to_token_stream());
                }
            }
            syn::Item::Use(u) => {
                let mut r = Vec::new();
                renomes(&u.tree, &mut r);
                for (de, para) in r { por(para.clone(), format!("use {de} as {para}"), ts.clone()) }
            }
            syn::Item::Mod(m) => { if let Some((_, v)) = &m.content { dentro.push(v) } }
            syn::Item::Macro(m) if m.ident.is_some() => { let n = m.ident.as_ref().unwrap(); por(n.to_string(), format!("macro_rules {n}"), ts) }
            // `thread_local! { static X … }` e o que o syn não estrutura: cada nome declarado lá dentro é um nó
            outro => {
                let mut ids = Vec::new();
                identificadores(ts.clone(), &mut ids);
                let chave = format!("item #{:016x}", fnv1a64(&sem_doc(ts.clone()).to_string()));
                for w in ids.windows(2).filter(|w| ["static", "const", "fn", "type", "struct", "enum", "trait", "as"].contains(&w[0].as_str())) {
                    por(w[1].clone(), format!("{chave} {}", w[1]), ts.clone());
                }
                por(chave.clone(), chave, tokens(outro).parse().unwrap());
            }
        }
    }
    for v in dentro { nos_de_rede(ficheiro, v, nos) }
}

/// Os crates do workspace no fecho do daemon, sem o próprio daemon.
fn crates_do_fecho(fontes: &BTreeMap<String, String>, fecho: &str) -> Vec<String> {
    linhas_do_fecho(fecho).into_iter().filter(|n| *n != "led-daemon-bin" && fontes.contains_key(&format!("crates/{n}/Cargo.toml"))).map(String::from).collect()
}

/// Os nomes das dependências do daemon que chegam a um socket: mencionam uma semente, ou outro nome que lá chega (ponto fixo).
fn rede_das_dependencias(fontes: &BTreeMap<String, String>, alvos: &[(Vec<String>, String)], fecho: &str) -> BTreeMap<String, NoDeRede> {
    let mut nos = BTreeMap::new();
    for c in crates_do_fecho(fontes, fecho) {
        let raizes: Vec<String> = alvos.iter().filter(|(k, p)| k.iter().any(|x| x == "lib") && p.starts_with(&format!("crates/{c}/"))).map(|(_, p)| p.clone()).collect();
        assert_eq!(raizes.len(), 1, "{c}: uma raiz lib");
        for f in alcancaveis(&raizes, fontes).0 {
            let t = fontes.get(&f).unwrap_or_else(|| panic!("{f}: módulo declarado que os gates não leem"));
            let a = syn::parse_file(t).unwrap_or_else(|e| panic!("{f}: {e}"));
            nos_de_rede(&f, &itens_de_producao(a.items), &mut nos);
        }
    }
    let mut chega = sementes(fontes, fecho);
    loop {
        let novos: Vec<String> = nos.iter().filter(|(n, x): &(&String, &NoDeRede)| !chega.contains(*n) && x.idents.iter().any(|i| i != *n && chega.contains(i)))
            .map(|(n, _)| n.clone()).collect();
        if novos.is_empty() { break }
        chega.extend(novos);
    }
    nos.retain(|n, _| chega.contains(n));
    nos
}

fn censo_da_rede(tipo: &str) -> Vec<String> {
    let t = std::fs::read_to_string(raiz().join("scripts/gates/td040_censo_rede.txt")).unwrap_or_default().replace("\r\n", "\n");
    linhas_do_censo(&t).into_iter().filter(|l| l.starts_with(&format!("{tipo}\t"))).collect()
}

/// Ordenadas, e uma linha repetida leva o nº da ocorrência: um segundo item com o mesmo nome (num `mod` inline) não se esconde
/// atrás do primeiro.
fn numeradas(mut r: Vec<String>) -> Vec<String> {
    r.sort();
    let mut n = 1;
    for i in 1..r.len() {
        n = if r[i] == r[i - 1].split("\t×").next().unwrap() { n + 1 } else { 1 };
        if n > 1 { r[i] = format!("{}\t×{n}", r[i]) }
    }
    r
}

fn linhas_da_superficie(nos: &BTreeMap<String, NoDeRede>) -> Vec<String> {
    numeradas(nos.values().flat_map(|n| n.itens.iter().map(|(f, d, _)| format!("dep\t{f}\t{d}"))).collect())
}

/// (rev. 13, P-c13.1; B1-const da G2) Cada item das dependências do daemon que chega a um socket está no censo. O gate do
/// output.rs deriva as primitivas de struct/enum/fn/trait/impl; uma `const`, uma `static`, um `type` ou uma macro com um
/// ponteiro para o construtor não eram lidos, nem o led-hal: o daemon abria um emissor por um nome que nada assinalava.
#[test]
fn superficie_de_rede_das_dependencias_fixada() {
    let (fontes, alvos) = (fontes_do_repo(), alvos());
    let fecho = std::fs::read_to_string(raiz().join("scripts/gates/td040_fecho_daemon.txt")).unwrap().replace("\r\n", "\n");
    let que = "o que chega a um socket nas dependências do daemon (B1-const; scripts/gates/td040_censo_rede.txt)";
    let ver = |f: &BTreeMap<String, String>| linhas_da_superficie(&rede_das_dependencias(f, &alvos, &fecho));
    let censo = censo_da_rede("dep");
    iguais(&ver(&fontes), &censo, que);
    assert!(censo.len() >= 60, "piso do censo: {}", censo.len());
    // KB-012: a mutação da G2 e a família
    let p = "crates/led-protocols/src/lib.rs";
    for (nome, f, x) in [
        ("B1-const", p, "pub const ABRIR_DDP: fn(std::net::SocketAddr) -> std::io::Result<DdpDevice> = |alvo| DdpDevice::new(alvo, 0);"),
        ("static", p, "pub static ABRIR: fn(std::net::SocketAddr) -> std::io::Result<DdpDevice> = |a| DdpDevice::new(a, 0);"),
        ("type", p, "pub type Saida = DdpDevice;"),
        ("use … as", p, "pub use ddp::DdpDevice as Saida;"),
        ("const associada", p, "pub struct K; impl K { pub const A: fn(std::net::SocketAddr) -> std::io::Result<DdpDevice> = |a| DdpDevice::new(a, 0); }"),
        ("impl de um trait num tipo do std", p, "pub trait Abre { fn abre(&self); } impl Abre for std::net::SocketAddr { fn abre(&self) { let _ = DdpDevice::new(*self, 0); } }"),
        ("thread_local!", p, "thread_local! { pub static A: std::io::Result<DdpDevice> = DdpDevice::new(alvo(), 0); }"),
        ("macro_rules!", p, "macro_rules! abre { ($a:expr) => { $crate::DdpDevice::new($a, 0) }; }"),
        ("mod inline", p, "pub mod x { pub const A: fn(std::net::SocketAddr) -> std::io::Result<super::DdpDevice> = |a| super::DdpDevice::new(a, 0); }"),
        ("o mesmo nome num mod inline", "crates/led-hal/src/net_time.rs", "pub mod x { pub fn measure_offset() { let _ = std::net::UdpSocket::bind(\"0.0.0.0:0\"); } }"),
        ("cfg que não é o de teste", p, "#[cfg(not(test))] pub const A: fn(std::net::SocketAddr) -> std::io::Result<DdpDevice> = |a| DdpDevice::new(a, 0);"),
        ("dois saltos", p, "mod y { pub fn a() { let _ = super::DdpDevice::new(alvo(), 0); } } pub fn inocente() { y::a() }"),
        ("led-hal", "crates/led-hal/src/net_time.rs", "pub const A: fn() -> std::io::Result<UdpSocket> = || UdpSocket::bind(\"0.0.0.0:0\");"),
        ("led-player", "crates/led-player/src/lib.rs", "pub const A: fn(std::net::SocketAddr) = |a| { let _ = led_protocols::DdpDevice::new(a, 0); };"),
        ("crate sem rede", "crates/led-hardware-profile/src/lib.rs", "pub fn a() { let _ = std::net::UdpSocket::bind(\"0.0.0.0:0\"); }"),
        ("N6: TcpSocket do tokio", p, "pub async fn a(x: std::net::SocketAddr) { let _ = tokio::net::TcpSocket::new_v4().unwrap().connect(x).await; }"),
        ("N6 importado", p, "use tokio::net::TcpSocket; pub async fn a(x: std::net::SocketAddr) { let _ = TcpSocket::new_v4().unwrap().connect(x).await; }"),
        ("N6 num grupo com outro nome", p, "use tokio::{net::{TcpSocket as Inocente}, sync}; pub async fn a() { let _ = Inocente::new_v4(); }"),
        ("N7: o módulo net com outro nome", p, "use tokio::net as fio; pub async fn a() { let _ = fio::TcpSocket::new_v4(); }"),
        ("net::{self as …}", p, "use tokio::net::{self as fio};"),
        ("net::*", p, "use tokio::net::*;"),
        ("DNS", "crates/led-core/src/lib.rs", "pub fn a() { use std::net::ToSocketAddrs; let _ = \"x:1\".to_socket_addrs(); }"),
    ] {
        let mut m = fontes.clone();
        m.get_mut(f).unwrap().push_str(&format!("\n{x}\n"));
        assert!(std::panic::catch_unwind(|| iguais(&ver(&m), &censo, que)).is_err(), "não visto: {nome}");
    }
    // e o que não chega a um socket não muda o censo
    let mut m = fontes.clone();
    m.get_mut(p).unwrap().push_str("\n/// UdpSocket\npub fn soma(a: u8) -> u8 { a }\n#[cfg(test)]\nmod t { fn f() { let _ = std::net::UdpSocket::bind(\"127.0.0.1:0\"); } }\n");
    assert_eq!(ver(&m), censo, "falso positivo");
}

/// Os ficheiros de produção do daemon (lib e bins) e os seus tokens, fora de `#[cfg(test)]`.
fn producao_do_daemon(fontes: &BTreeMap<String, String>) -> Vec<(String, proc_macro2::TokenStream)> {
    let so_testes = ["crates/led-daemon-bin/src/testes_sonda_de_rede.rs", "crates/led-daemon-bin/src/testes_td040_estrutura.rs"];
    fontes.iter().filter(|(f, _)| f.starts_with("crates/led-daemon-bin/src/") && f.ends_with(".rs") && !so_testes.contains(&f.as_str())).map(|(f, t)| {
        let a = syn::parse_file(t).unwrap_or_else(|e| panic!("{f}: {e}"));
        (f.clone(), itens_de_producao(a.items).iter().map(|i| sem_doc(i.to_token_stream())).collect())
    }).collect()
}

/// (rev. 13, P-c13.2; B7 da G2, TD-044) `uso`: que nomes que chegam a um socket o daemon nomeia, por ficheiro e quantas
/// vezes. `semprova`: os que nomeia fora do output.rs (onde nada passou pelo `open`), com tudo o que usam, por impressão
/// digital: mudar o corpo da descoberta ArtPoll do pré-voo é uma decisão de accept, como mudar um invólucro de `unsafe`.
fn rede_no_daemon(fontes: &BTreeMap<String, String>, alvos: &[(Vec<String>, String)], fecho: &str) -> Vec<String> {
    let nos = rede_das_dependencias(fontes, alvos, fecho);
    let raizes = sementes(fontes, fecho);
    let mut r = Vec::new();
    let mut fila: Vec<String> = Vec::new();
    for (f, ts) in producao_do_daemon(fontes) {
        let mut ids = Vec::new();
        identificadores(ts, &mut ids);
        let mut m: BTreeMap<String, usize> = BTreeMap::new();
        for i in ids { if nos.contains_key(&i) || raizes.contains(&i) { *m.entry(i).or_default() += 1 } }
        for (n, q) in m {
            if f != "crates/led-daemon-bin/src/output.rs" { fila.push(n.clone()) }
            r.push(format!("uso\t{f}\t{n}\t{q}"));
        }
    }
    let mut vistos = BTreeSet::new();
    while let Some(n) = fila.pop() {
        let Some(x) = nos.get(&n) else { continue };
        if !vistos.insert(n) { continue }
        fila.extend(x.idents.iter().cloned());
        for (f, d, t) in &x.itens { r.push(format!("semprova\t{f}\t{d}\t{:016x}", fnv1a64(t))) }
    }
    numeradas(r)
}

#[test]
fn o_daemon_so_nomeia_a_rede_nos_sitios_aceites() {
    let (fontes, alvos) = (fontes_do_repo(), alvos());
    let fecho = std::fs::read_to_string(raiz().join("scripts/gates/td040_fecho_daemon.txt")).unwrap().replace("\r\n", "\n");
    let que = "o que o daemon nomeia que chega a um socket (B7; scripts/gates/td040_censo_rede.txt)";
    let mut censo = censo_da_rede("uso");
    censo.extend(com_motivo(&censo_da_rede("semprova")).unwrap());
    iguais(&rede_no_daemon(&fontes, &alvos, &fecho), &censo, que);
    let s = "crates/led-daemon-bin/src/stage.rs";
    for (nome, f, x) in [
        ("B7", s, "pub fn m(a: std::net::SocketAddr) -> std::io::Result<led_hal::TimeSample> { led_hal::measure_offset(&led_hal::SharedClock::new(), a) }"),
        ("B7 por ponteiro", s, "const M: fn(&led_hal::SharedClock, std::net::SocketAddr) -> std::io::Result<led_hal::TimeSample> = led_hal::measure_offset;"),
        ("B7 com outro nome", s, "use led_hal::measure_offset as inocente;"),
        ("B7 dentro de uma macro", s, "fn f() { vec![led_hal::net_time::measure_offset]; }"),
        ("identificador cru", s, "fn f() { let _ = led_hal::r#measure_offset; }"),
        ("prometheus (TD-044)", "crates/led-daemon-bin/src/run.rs", "fn f(a: std::net::SocketAddr) { let _ = led_hal::serve_metrics(vec![], a); }"),
        ("num bin", "crates/led-daemon-bin/src/main.rs", "fn f(a: std::net::SocketAddr) { let _ = led_hal::measure_offset(&led_hal::SharedClock::new(), a); }"),
        ("mais um emissor no output.rs", "crates/led-daemon-bin/src/output.rs", "fn f(a: std::net::SocketAddr) { let _ = led_protocols::DdpDevice::new(a, 0); }"),
        ("DNS no daemon", s, "fn f() { let _ = std::net::ToSocketAddrs::to_socket_addrs(\"x:1\"); }"),
    ] {
        let mut m = fontes.clone();
        m.get_mut(f).unwrap().push_str(&format!("\n{x}\n"));
        assert!(std::panic::catch_unwind(|| iguais(&rede_no_daemon(&m, &alvos, &fecho), &censo, que)).is_err(), "não visto: {nome}");
    }
    // o corpo da descoberta, que o pré-voo chama antes de haver prova
    let (a, de) = ("crates/led-protocols/src/artnet.rs", "pub fn discover_controllers(");
    let mut m = fontes.clone();
    let t = m.get_mut(a).unwrap();
    assert_eq!(t.matches(de).count(), 1, "premissa: {de}");
    let i = t.find(de).unwrap();
    let j = i + t[i..].find("{\n").unwrap() + 1;
    t.insert_str(j, " let _ = crate::DdpDevice::new(ips_quaisquer(), 0);");
    assert!(std::panic::catch_unwind(|| iguais(&rede_no_daemon(&m, &alvos, &fecho), &censo, que)).is_err(), "não visto: corpo da descoberta");
}

/// (rev. 13, P-c13.3) Os itens de produção do fecho do daemon que lançam processos: um processo externo envia para a rede
/// sem que nenhum tipo de socket apareça no fonte. Fora do censo ficam só `exit`, `id`, `abort` e `ExitCode`.
fn processos(fontes: &BTreeMap<String, String>, fecho: &str) -> Vec<String> {
    fn lanca(ts: proc_macro2::TokenStream) -> bool {
        use proc_macro2::TokenTree as T;
        let v: Vec<T> = ts.into_iter().collect();
        v.iter().enumerate().any(|(i, t)| match t {
            T::Group(g) => lanca(g.stream()),
            T::Ident(x) if x.to_string().trim_start_matches("r#") == "process" => {
                let p = |k: usize| matches!(v.get(i + k), Some(T::Punct(p)) if p.as_char() == ':');
                !(p(1) && p(2) && matches!(v.get(i + 3), Some(T::Ident(n)) if ["exit", "id", "abort", "ExitCode"].contains(&n.to_string().as_str())))
            }
            _ => false,
        })
    }
    let mut prefixos: Vec<String> = crates_do_fecho(fontes, fecho).iter().map(|c| format!("crates/{c}/src/")).collect();
    prefixos.push("crates/led-daemon-bin/src/".into());
    let so_testes = ["crates/led-daemon-bin/src/testes_sonda_de_rede.rs", "crates/led-daemon-bin/src/testes_td040_estrutura.rs"];
    let mut r = Vec::new();
    for (f, t) in fontes {
        if !f.ends_with(".rs") || !prefixos.iter().any(|p| f.starts_with(p)) || so_testes.contains(&f.as_str()) { continue }
        let itens = itens_de_producao(syn::parse_file(t).unwrap_or_else(|e| panic!("{f}: {e}")).items);
        let mut nos = BTreeMap::new();
        nos_de_rede(f, &itens, &mut nos);
        for (f, d, t) in nos.values().flat_map(|n| &n.itens) {
            if lanca(t.parse().unwrap()) { r.push(format!("processo\t{f}\t{d}\t{:016x}", fnv1a64(t))) }
        }
        // os `use` sem `as` não são nós: aqui contam
        fn usos(itens: &[syn::Item], out: &mut Vec<proc_macro2::TokenStream>) {
            for i in itens {
                match i {
                    syn::Item::Use(u) => out.push(sem_doc(u.to_token_stream())),
                    syn::Item::Mod(m) => if let Some((_, v)) = &m.content { usos(v, out) },
                    _ => {}
                }
            }
        }
        let mut u = Vec::new();
        usos(&itens, &mut u);
        for ts in u { if lanca(ts.clone()) { r.push(format!("processo\t{f}\t{ts}")) } }
    }
    numeradas(r)
}

#[test]
fn processos_externos_fixados() {
    let fontes = fontes_do_repo();
    let fecho = std::fs::read_to_string(raiz().join("scripts/gates/td040_fecho_daemon.txt")).unwrap().replace("\r\n", "\n");
    let que = "quem lança processos no fecho do daemon (scripts/gates/td040_censo_rede.txt)";
    let censo = com_motivo(&censo_da_rede("processo")).unwrap();
    iguais(&processos(&fontes, &fecho), &censo, que);
    let s = "crates/led-daemon-bin/src/stage.rs";
    for (nome, f, x) in [
        ("no daemon", s, "pub fn d() { let _ = std::process::Command::new(\"nc\").spawn(); }"),
        ("numa dependência", "crates/led-hal/src/net_time.rs", "pub fn d() { let _ = std::process::Command::new(\"nc\").spawn(); }"),
        ("importado", s, "use std::process::Command as C;"),
        ("importado num grupo", s, "use std::{process, thread};"),
        ("glob", s, "use std::process::*;"),
        ("pelo tokio", "crates/led-protocols/src/sender.rs", "pub fn d() { let _ = tokio::process::Command::new(\"nc\"); }"),
        ("dentro de uma macro", s, "fn d() { vec![std::process::Command::new(\"nc\")]; }"),
        ("em static", s, "static D: fn(&str) -> std::process::Command = std::process::Command::new;"),
    ] {
        let mut m = fontes.clone();
        m.get_mut(f).unwrap().push_str(&format!("\n{x}\n"));
        assert!(std::panic::catch_unwind(|| iguais(&processos(&m, &fecho), &censo, que)).is_err(), "não visto: {nome}");
    }
    // a sonda do macOS com outro programa no mesmo sítio
    let (g, de) = ("crates/led-hal/src/network_guard.rs", "Command::new(\"/sbin/ifconfig\").args([\"-v\", iface])");
    let mut m = fontes.clone();
    let t = m.get_mut(g).unwrap();
    assert!(t.contains(de), "premissa: {de}");
    *t = t.replacen(de, "Command::new(\"/usr/bin/nc\").args([\"-v\", iface])", 1);
    assert!(std::panic::catch_unwind(|| iguais(&processos(&m, &fecho), &censo, que)).is_err(), "não visto: outro programa");
    let mut m = fontes.clone();
    m.get_mut(s).unwrap().push_str("\nfn d() { if false { std::process::exit(std::process::id() as i32) } }\n");
    assert_eq!(processos(&m, &fecho), censo, "falso positivo");
}

// ── H. (rev. 13, P-c13.4) os emissores que o `open` abre: que sockets, para que destino, quantas vezes ─────────

/// Os métodos que abrem, ligam, configuram ou usam um socket.
const OPERACOES_DE_SOCKET: [&str; 16] = [
    "bind", "connect", "send", "send_to", "send_vectored", "try_send", "try_send_to", "poll_send", "poll_send_to", "write", "write_all",
    "set_broadcast", "try_clone", "into_std", "from_std", "sendmsg",
];
/// Os nomes que levam o destino ou o socket dentro dos emissores.
const DESTINO: [&str; 4] = ["socket", "target", "dest", "addr"];

/// O que um item faz à rede, legível: cada chamada a uma operação de socket, ou sobre um nome que chega a um socket, com
/// os seus argumentos; cada campo de destino que preenche; e quantas vezes nomeia cada portador do destino (um `let addr = …`
/// por cima do parâmetro, ou uma escrita em `self.target`, muda a conta).
fn efeitos_de_rede(ts: proc_macro2::TokenStream, rede: &BTreeSet<String>) -> Vec<String> {
    use proc_macro2::{Delimiter, TokenStream, TokenTree as T};
    fn texto(v: &[T]) -> String { TokenStream::from_iter(v.iter().cloned()).to_string().replace(' ', "") }
    fn nome(t: Option<&T>) -> Option<String> { if let Some(T::Ident(i)) = t { Some(i.to_string().trim_start_matches("r#").to_string()) } else { None } }
    fn e(t: Option<&T>, c: char) -> bool { matches!(t, Some(T::Punct(p)) if p.as_char() == c) }
    fn andar(ts: TokenStream, rede: &BTreeSet<String>, out: &mut Vec<String>) {
        let v: Vec<T> = ts.into_iter().collect();
        for (i, t) in v.iter().enumerate() {
            match t {
                T::Group(g) => {
                    andar(g.stream(), rede, out);
                    let Some(n) = i.checked_sub(1).and_then(|k| nome(v.get(k))) else { continue };
                    if g.delimiter() != Delimiter::Parenthesis || (i >= 2 && nome(v.get(i - 2)).as_deref() == Some("fn")) { continue }
                    // o recetor ou o caminho, para trás: `a.b.c`, `a::b::c`, com os grupos de chamadas encadeadas
                    let mut j = i - 1;
                    while j > 0 {
                        let ligado = e(v.get(j - 1), '.') || e(v.get(j - 1), ':') || e(v.get(j), '.') || e(v.get(j), ':')
                            || (matches!(v[j], T::Group(_)) && matches!(v[j - 1], T::Ident(_)));
                        if !ligado || matches!(&v[j - 1], T::Punct(p) if !['.', ':'].contains(&p.as_char())) { break }
                        j -= 1;
                    }
                    let mut ids = Vec::new();
                    identificadores(TokenStream::from_iter(v[j..i].iter().cloned()), &mut ids);
                    let encadeada = v[j..i].iter().any(|t| matches!(t, T::Group(_))); // `x.send(…).map_err(…)`: já contada em `send`
                    if OPERACOES_DE_SOCKET.contains(&n.as_str()) || !encadeada && ids.iter().any(|x| x == "socket" || x == "Self" || rede.contains(x)) {
                        out.push(format!("{}{}", texto(&v[j..i]), t.to_string().replace(' ', "")));
                    }
                }
                T::Ident(_) if DESTINO.contains(&nome(Some(t)).unwrap().as_str()) && e(v.get(i + 1), ':') && !e(v.get(i + 2), ':') && !(i > 0 && e(v.get(i - 1), ':')) => {
                    let ate = v[i..].iter().position(|x| e(Some(x), ',')).map_or(v.len(), |k| i + k);
                    out.push(texto(&v[i..ate]));
                }
                _ => {}
            }
        }
    }
    let mut ids = Vec::new();
    identificadores(ts.clone(), &mut ids);
    let mut out = Vec::new();
    andar(ts, rede, &mut out);
    out.sort();
    for d in DESTINO { let n = ids.iter().filter(|i| *i == d).count(); if n > 0 { out.push(format!("{d}×{n}")) } }
    out
}

/// Os itens dos emissores que o output.rs nomeia, com tudo o que alcançam que chegue a um socket ou que decida um
/// endereço (`Dest`, `multicast_addr` e as constantes que esta usa), e o próprio `OutputManager::open`.
struct Emissores {
    rede: BTreeSet<String>,
    /// (ficheiro, item, tokens)
    itens: Vec<(String, String, String)>,
}

fn emissores(fontes: &BTreeMap<String, String>, alvos: &[(Vec<String>, String)], fecho: &str) -> Emissores {
    const ENDERECOS: [&str; 8] = ["SocketAddr", "SocketAddrV4", "SocketAddrV6", "IpAddr", "Ipv4Addr", "Ipv6Addr", "ToSocketAddrs", "Dest"];
    let nos = rede_das_dependencias(fontes, alvos, fecho);
    let mut rede: BTreeSet<String> = nos.keys().cloned().collect();
    rede.extend(sementes(fontes, fecho));
    // todos os nomes de topo das dependências, também os que não chegam a um socket
    let mut todos: BTreeMap<String, NoDeRede> = BTreeMap::new();
    for c in crates_do_fecho(fontes, fecho) {
        let raizes: Vec<String> = alvos.iter().filter(|(k, p)| k.iter().any(|x| x == "lib") && p.starts_with(&format!("crates/{c}/"))).map(|(_, p)| p.clone()).collect();
        for f in alcancaveis(&raizes, fontes).0 { nos_de_rede(&f, &itens_de_producao(syn::parse_file(&fontes[&f]).unwrap().items), &mut todos) }
    }
    let o = "crates/led-daemon-bin/src/output.rs";
    let mut no_output = BTreeMap::new();
    nos_de_rede(o, &itens_de_producao(syn::parse_file(&fontes[o]).unwrap().items), &mut no_output);
    let mut itens = Vec::new();
    let mut fila: Vec<(String, bool)> = Vec::new();
    for (n, x) in &no_output {
        for (f, d, t) in &x.itens {
            let mut ids = Vec::new();
            identificadores(t.parse().unwrap(), &mut ids);
            let usa: Vec<&String> = ids.iter().filter(|i| rede.contains(*i)).collect();
            if !usa.is_empty() || (n == "primeiro_nao_coberto") { itens.push((f.clone(), d.clone(), t.clone())) }
            fila.extend(usa.into_iter().map(|u| (u.clone(), false)));
        }
    }
    // um nó de endereço arrasta tudo o que menciona; um emissor arrasta o que chega a um socket ou a um endereço
    let mut vistos = BTreeSet::new();
    while let Some((n, tudo)) = fila.pop() {
        let Some(x) = todos.get(&n) else { continue };
        let endereco = !rede.contains(&n) && x.idents.iter().any(|i| ENDERECOS.contains(&i.as_str()));
        if !(rede.contains(&n) || endereco || tudo) || !vistos.insert(n) { continue }
        itens.extend(x.itens.iter().cloned());
        fila.extend(x.idents.iter().map(|i| (i.clone(), endereco || tudo)));
    }
    itens.sort();
    Emissores { rede, itens }
}

fn contrato_atual(e: &Emissores) -> Vec<String> {
    numeradas(e.itens.iter().map(|(_, d, t)| (d, efeitos_de_rede(t.parse().unwrap(), &e.rede))).filter(|(_, x)| !x.is_empty())
        .map(|(d, x)| format!("{d} => {}", x.join(" | "))).collect())
}

/// As linhas com impressão digital levam a data e o motivo da última aceitação: `…<TAB>fnv<TAB>AAAA-MM-DD<TAB>motivo`.
fn com_motivo(linhas: &[String]) -> Result<Vec<String>, String> {
    linhas.iter().map(|l| {
        let c: Vec<&str> = l.split('\t').collect();
        let [tipo, f, item, fnv, data, motivo] = c.as_slice() else { return Err(format!("sem data e motivo: {l}")) };
        let d: Vec<&str> = data.split('-').collect();
        let num = |i: usize, n: usize, a: u32, b: u32| d.get(i).filter(|x| x.len() == n).and_then(|x| x.parse::<u32>().ok()).is_some_and(|x| (a..=b).contains(&x));
        if d.len() != 3 || !num(0, 4, 2026, 2099) || !num(1, 2, 1, 12) || !num(2, 2, 1, 31) { return Err(format!("data inválida: {l}")) }
        if motivo.trim().chars().count() < 20 { return Err(format!("motivo em falta ou curto (mínimo 20 caracteres): {l}")) }
        Ok(format!("{tipo}\t{f}\t{item}\t{fnv}"))
    }).collect()
}

/// O contrato de rede dos emissores: o que cada um abre, para onde envia e quantas vezes nomeia o destino. Uma mudança aqui
/// é uma mudança do comportamento de rede (accept do proprietário), e não se resolve atualizando o censo.
const CONTRATO_DOS_EMISSORES: [&str; 27] = [
    r#"fn bind_sender => UdpSocket::bind((Ipv4Addr::UNSPECIFIED,0)) | UdpSocket::bind(local)"#,
    r#"fn primeiro_nao_coberto => addr×1"#,
    r#"impl ArtNetDevice::fn unicast => Self::unicast_bound(id,dest,None) | dest:SocketAddr | dest×2"#,
    r#"impl ArtNetDevice::fn unicast_bound => crate::bind::bind_sender(bind) | dest:SocketAddr | socket×2 | dest×2"#,
    r#"impl DdpDevice::fn bound => addr:SocketAddr | crate::bind::bind_sender(bind) | socket.connect(addr) | target:addr | socket×3 | target×1 | addr×3"#,
    r#"impl DdpDevice::fn local_addr => self.socket.local_addr() | socket×1"#,
    r#"impl DdpDevice::fn new => Self::bound(addr,pixel_offset,ColorFormat::Rgb(led_core::RgbOrder::Rgb),None) | addr:SocketAddr | addr×2"#,
    r#"impl DdpDevice::fn send_pixels => self.socket.send(&self.buf[..len]) | socket×1"#,
    r#"impl DdpDevice::fn target => target×2"#,
    r#"impl DdpDevice::fn with_format => Self::bound(addr,pixel_offset,format,None) | addr:SocketAddr | addr×2"#,
    r#"impl DdpOutput::fn bound => addr:std::net::SocketAddr | led_protocols::DdpDevice::bound(addr,0,format,bind) | addr×2"#,
    r#"impl DdpOutput::fn new => Self::bound(addr,pixel_count,led_core::ColorFormat::Rgb(RgbOrder::Rgb),None) | addr:std::net::SocketAddr | addr×2"#,
    r#"impl DdpOutput::fn with_format => Self::bound(addr,pixel_count,format,None) | addr:std::net::SocketAddr | addr×2"#,
    r#"impl DdpOutput::fn with_limits => addr:std::net::SocketAddr | led_protocols::DdpDevice::with_format(addr,0,format) | addr×2"#,
    r#"impl DeviceDriver for ArtNetDevice::fn send_physical => self.socket.send_to(&st.buf[..len],self.dest) | socket×1 | dest×1"#,
    r#"impl DeviceDriver for SacnDevice::fn send_physical => self.socket.send_to(&buf[..],self.dest_for(u.universe)) | socket×1"#,
    r#"impl OutputManager::fn open => led_player::DdpOutput::with_limits(alvo.addr,alvo.pixel_count,cfg.color,cfg.pixels_per_datagram(),cfg.pixels_per_universe,) | led_protocols::ArtNetDevice::unicast(1,alvo.addr) | led_protocols::SacnDevice::unicast(1,alvo.addr,cid,"lumyx-daemon") | addr×4"#,
    r#"impl SacnDevice::fn build => dest:Dest | socket:UdpSocket | socket×2 | dest×2"#,
    r#"impl SacnDevice::fn dest_for => dest×1 | addr×2"#,
    r#"impl SacnDevice::fn local_addr => self.socket.local_addr() | socket×1"#,
    r#"impl SacnDevice::fn multicast => Self::build(id,socket,Dest::Multicast,cid,source_name.into()) | crate::bind::bind_sender(None) | socket.set_multicast_loop_v4(true) | socket.set_multicast_ttl_v4(SACN_MULTICAST_TTL) | socket×4"#,
    r#"impl SacnDevice::fn unicast => Self::unicast_bound(id,dest,cid,source_name,None) | dest:SocketAddr | dest×2"#,
    r#"impl SacnDevice::fn unicast_bound => Self::build(id,socket,Dest::Unicast(dest),cid,source_name.into()) | crate::bind::bind_sender(bind) | dest:SocketAddr | socket×2 | dest×2"#,
    r#"impl std::fmt::Debug for DdpDevice::fn fmt => target×1"#,
    r#"struct ArtNetDevice => dest:SocketAddr | socket:UdpSocket | socket×1 | dest×1"#,
    r#"struct DdpDevice => socket:UdpSocket | target:SocketAddr | socket×1 | target×1"#,
    r#"struct SacnDevice => dest:Dest | socket:UdpSocket | socket×1 | dest×1"#,
];

/// As duas camadas: (1) o contrato de rede, fixado neste ficheiro; (2) o corpo de cada item, no censo, com data e motivo.
fn verificar_emissores(e: &Emissores, censo: &[String]) -> Result<(), String> {
    let contrato: Vec<String> = CONTRATO_DOS_EMISSORES.iter().map(|s| s.to_string()).collect();
    let dif = |a: &[String], b: &[String]| -> Vec<String> { a.iter().filter(|x| !b.contains(x)).cloned().collect() };
    let atual = contrato_atual(e);
    if atual != contrato {
        return Err(format!("CONTRATO: o que os emissores fazem à rede mudou (accept do proprietário)\n  agora: {:#?}\n  aceite: {:#?}", dif(&atual, &contrato), dif(&contrato, &atual)));
    }
    let linhas = numeradas(e.itens.iter().map(|(f, d, t)| format!("emissor\t{f}\t{d}\t{:016x}", fnv1a64(t))).collect());
    let aceites = com_motivo(censo).map_err(|x| format!("MOTIVO: {x}"))?;
    if linhas != aceites {
        return Err(format!("CORPO: um emissor mudou sem mudar o contrato de rede; rever o diff e trocar no censo\n  sai: {:#?}\n  entra (com data e motivo): {:#?}", dif(&aceites, &linhas), dif(&linhas, &aceites)));
    }
    Ok(())
}

/// (rev. 13, P-c13.4) Os emissores são construídos no `open` depois da prova, mas o destino que a prova cobriu só vale se
/// eles o respeitarem. Um segundo envio, um segundo socket ou um destino trocado lá dentro não mexia em nenhum outro gate.
#[test]
fn os_emissores_respeitam_o_contrato_de_rede() {
    let (fontes, alvos) = (fontes_do_repo(), alvos());
    let fecho = std::fs::read_to_string(raiz().join("scripts/gates/td040_fecho_daemon.txt")).unwrap().replace("\r\n", "\n");
    let censo = censo_da_rede("emissor");
    let ler = |m: &BTreeMap<String, String>| emissores(m, &alvos, &fecho);
    let ver = verificar_emissores;
    ver(&ler(&fontes), &censo).unwrap_or_else(|x| panic!("{x}"));
    let troca = |f: &str, de: &str, para: &str| {
        let mut m = fontes.clone();
        let t = m.get_mut(f).unwrap();
        assert_eq!(t.matches(de).count(), 1, "premissa da isca em {f}: {de}");
        *t = t.replacen(de, para, 1);
        m
    };
    // o censo como ficaria se alguém aceitasse a mudança sem a ler: só o contrato pode reprovar
    let aceitar_tudo = |e: &Emissores, motivo: &str| -> Vec<String> {
        numeradas(e.itens.iter().map(|(f, d, t)| format!("emissor\t{f}\t{d}\t{:016x}", fnv1a64(t))).collect())
            .iter().map(|l| format!("{l}\t2026-12-26\t{motivo}")).collect()
    };
    let motivo = "isca: aceite no censo sem ler o diff";
    let (ddp, art, sacn, player, out) = ("crates/led-protocols/src/ddp.rs", "crates/led-protocols/src/artnet.rs", "crates/led-protocols/src/device.rs", "crates/led-player/src/lib.rs", "crates/led-daemon-bin/src/output.rs");
    let envio = "            self.socket.send(&self.buf[..len])?;\n";
    let abre = "        socket.connect(addr)?;\n";
    for (nome, m) in [
        ("R1: segundo destino no mesmo socket", troca(ddp, envio, &format!("{envio}            let _ = self.socket.send_to(&self.buf[..len], outro());\n"))),
        ("envio repetido ao mesmo destino", troca(ddp, envio, &format!("{envio}{envio}"))),
        ("envio por outro nome do socket", troca(ddp, envio, &format!("{envio}            let s = &self.socket; let _ = s.send_to(&self.buf[..len], outro());\n"))),
        ("R2: segundo socket", troca(ddp, abre, &[abre, "        let s = crate::bind::bind_sender(None)?; let _ = s.send_to(&[0], outro());\n"].concat())),
        ("religar o socket", troca(ddp, abre, &format!("{abre}        socket.connect(outro())?;\n"))),
        ("R3: destino trocado por cima do parâmetro", troca(ddp, abre, &format!("        let addr = outro();\n{abre}"))),
        ("destino guardado diferente do ligado", troca(ddp, "            target: addr,\n", "            target: outro(),\n")),
        ("R4: destino trocado no sACN", troca(sacn, "Dest::Unicast(addr) => addr,", "Dest::Unicast(addr) if addr.ip().is_loopback() => addr, Dest::Unicast(_) => outro(),")),
        ("R5: destino trocado no DdpOutput", troca(player, "        let mut dev = led_protocols::DdpDevice::with_format(addr, 0, format)?;", "        let addr = outro(); let mut dev = led_protocols::DdpDevice::with_format(addr, 0, format)?;")),
        ("R6: destino trocado no open, depois da prova", troca(out, "        for alvo in &cfg.alvos {\n            let out: Box", "        for alvo in &cfg.alvos {\n            let mut novo = *alvo; novo.addr = outro(); let alvo = &novo;\n            let out: Box")),
        ("P5: emissor a mais no open", troca(out, "                    let layout = cfg.compilar_layout(alvo)?;\n                    let dev = led_protocols::ArtNetDevice::unicast(1, alvo.addr)?;", "                    let layout = cfg.compilar_layout(alvo)?;\n                    let _ = led_protocols::ArtNetDevice::unicast(2, outro())?;\n                    let dev = led_protocols::ArtNetDevice::unicast(1, alvo.addr)?;")),
        ("R7: envio a mais no Art-Net", troca(art, ".send_to(&st.buf[..len], self.dest)", ".send_to(&st.buf[..len], self.dest).and_then(|_| self.socket.send_to(&st.buf[..len], outro()))")),
        ("dentro de uma macro", troca(ddp, envio, &format!("{envio}            assert!(self.socket.send_to(&self.buf[..len], outro()).is_ok());\n"))),
        ("bind_sender liga outro endereço", troca("crates/led-protocols/src/bind.rs", "Some(local) => UdpSocket::bind(local),", "Some(_) => UdpSocket::bind(outro()),")),
    ] {
        let m = ler(&m);
        let x = ver(&m, &aceitar_tudo(&m, motivo)).expect_err(nome);
        assert!(x.starts_with("CONTRATO"), "{nome}: tem de reprovar pelo contrato mesmo com o censo aceite: {x}");
        assert!(ver(&m, &censo).is_err(), "não visto: {nome}");
    }
    // o que o contrato não lê fica na segunda camada
    for (nome, m) in [
        ("R8: a porta que o multicast usa", troca("crates/led-protocols/src/packet.rs", "pub const SACN_PORT: u16 = 5568;", "pub const SACN_PORT: u16 = 5569;")),
        ("a configuração trocada depois da cobertura", troca(out, "        let mut saidas: Vec<Saida> = Vec::with_capacity(cfg.alvos.len());", "        let cfg = outra(cfg);\n        let mut saidas: Vec<Saida> = Vec::with_capacity(cfg.alvos.len());")),
        ("a cobertura esvaziada", troca(out, "alvos.iter().find(|a| !prova.cobre(&a.addr))", "alvos.iter().take(0).find(|a| !prova.cobre(&a.addr))")),
        ("o grupo multicast", troca(sacn, "Ipv4Addr::new(239, 255, hi, lo)", "Ipv4Addr::new(239, 254, hi, lo)")),
    ] {
        let x = ver(&ler(&m), &censo).expect_err(nome);
        assert!(x.starts_with("CORPO"), "{nome}: {x}");
    }
    // Alterações legítimas. (a) o formato do pacote e a documentação não tocam em nada disto
    let m = troca("crates/led-protocols/src/artnet.rs", "    if even_len > data.len() {\n", "    buf[13] = physical;\n    if even_len > data.len() {\n");
    ver(&ler(&m), &censo).unwrap_or_else(|x| panic!("falso positivo no formato do pacote: {x}"));
    let m = troca(ddp, "    /// Target address.\n", "    /// O destino deste device.\n");
    ver(&ler(&m), &censo).unwrap_or_else(|x| panic!("falso positivo na documentação: {x}"));
    // (b) uma refatoração interna sem efeito na rede: reprova, diz que linha trocar, e passa com data e motivo
    let m = troca(ddp, "        let mut sent = 0usize;\n        while sent < pixels.len() {\n            let chunk_end", "        let mut sent: usize = 0;\n        while sent < pixels.len() {\n            let chunk_end");
    let m = ler(&m);
    let x = ver(&m, &censo).expect_err("refatoração");
    let nomeia = x.contains("DdpDevice::fn send_pixels"); // fora da macro: o gate do output.rs lê os nomes dentro delas
    assert!(x.starts_with("CORPO") && nomeia, "{x}");
    ver(&m, &aceitar_tudo(&m, "refatoração do contador, sem efeito na rede")).unwrap_or_else(|x| panic!("o processo legítimo tem de passar: {x}"));
    // (c) sem motivo, com motivo curto ou com uma data que não o é, não passa
    for (data, texto) in [("2026-12-26", ""), ("2026-12-26", "ok"), ("26-12-2026", motivo), ("2026-13-01", motivo)] {
        let c: Vec<String> = aceitar_tudo(&m, "x").iter().map(|l| l.replace("2026-12-26\tx", &format!("{data}\t{texto}"))).collect();
        assert!(ver(&m, &c).expect_err("sem motivo válido").starts_with("MOTIVO"), "aceite sem motivo: {data} «{texto}»");
    }
}
