//! ADR-0027 — **o caminho B**: o contrato gerado é confrontado com o **texto-fonte** Rust.
//!
//! # Porque este ficheiro não usa `EstadoUi::ALL`
//!
//! De propósito. O gerador (`src/contract.rs`) usa os valores compilados; se este gate
//! usasse os mesmos, os dois partilhariam o **mesmo engano**: uma variante acrescentada ao
//! `enum` e esquecida no `ALL` sairia em falta do TypeScript, e o ficheiro versionado —
//! gerado pelo mesmo caminho — concordaria. Verde, e errado.
//!
//! Este gate lê o **texto** dos ficheiros `.rs` e extrai os literais dos `match` exaustivos
//! (que o compilador obriga a manter completos) e das `const`. É o **controlo negativo** do
//! gerador. Mesma técnica do `surface_gate.rs` e do
//! `nenhum_valor_fisico_esta_escrito_a_mao_no_caminho_da_saida` (GS4.4).
//!
//! # A regra que impede este gate de ser falso-verde
//!
//! Uma extração que devolva **zero** literais é tratada como **falha**, nunca como "nada a
//! verificar" — a forma mais barata do KB-012, e a que já mordeu este repo (Miri N=0).

use led_console_bin::contract::gerar_typescript;
use std::sync::LazyLock;

/// No checkout Windows (autocrlf) o fonte chega com `\r\n` e o `include_str!` não normaliza: as âncoras de texto
/// destes gates têm de ver `\n`.
static TRUTH_RS: LazyLock<String> = LazyLock::new(|| include_str!("../src/truth.rs").replace("\r\n", "\n"));
static SURFACE_RS: LazyLock<String> = LazyLock::new(|| include_str!("../src/surface.rs").replace("\r\n", "\n"));
static DAEMON_RS: LazyLock<String> = LazyLock::new(|| include_str!("../../led-daemon/src/lib.rs").replace("\r\n", "\n"));
static PROTO_RS: LazyLock<String> = LazyLock::new(|| include_str!("../../led-daemon-bin/src/proto.rs").replace("\r\n", "\n"));
/// O **produtor** do corpo de `/api/state`: o arm `Cmd::Status` escreve os campos aqui.
static SERVER_RS: LazyLock<String> = LazyLock::new(|| include_str!("../../led-daemon-bin/src/server.rs").replace("\r\n", "\n"));
/// O artefacto versionado que o frontend importa.
const TS_VERSIONADO: &str = include_str!("../contract/lumyx-contract.generated.ts");

/// Linhas de código — comentários podem citar qualquer coisa legitimamente.
fn codigo(fonte: &str) -> impl Iterator<Item = &str> {
    fonte.lines().map(|l| l.trim()).filter(|t| !t.starts_with("//") && !t.starts_with('*'))
}

/// Extrai os literais de um `match` exaustivo `Tipo::Variante => "valor"`.
///
/// O `match` é a estrutura certa para ler: o compilador **obriga-o** a cobrir todas as
/// variantes, portanto uma variante nova aparece aqui quer o autor se lembre do `ALL` ou não.
fn valores_do_match(fonte: &str, tipo: &str) -> Vec<String> {
    let marca = format!("{tipo}::");
    codigo(fonte)
        .filter(|l| l.contains(&marca) && l.contains("=> \""))
        .filter_map(|l| {
            let i = l.find("=> \"")? + 4;
            let resto = &l[i..];
            let j = resto.find('"')?;
            Some(resto[..j].to_string())
        })
        .collect()
}

/// Extrai os valores de `pub const NOME: &str = "valor";` dentro de um módulo.
fn valores_das_consts(fonte: &str) -> Vec<String> {
    codigo(fonte)
        .filter(|l| l.starts_with("pub const ") && l.contains(": &str = \""))
        .filter_map(|l| {
            let i = l.find(": &str = \"")? + 10;
            let resto = &l[i..];
            let j = resto.find('"')?;
            Some(resto[..j].to_string())
        })
        .collect()
}

/// Extrai os `caminho: "..."` da tabela `ROTAS`.
fn caminhos_das_rotas(fonte: &str) -> Vec<String> {
    codigo(fonte)
        .filter(|l| l.starts_with("caminho: \""))
        .filter_map(|l| {
            let resto = &l["caminho: \"".len()..];
            let j = resto.find('"')?;
            Some(resto[..j].to_string())
        })
        .collect()
}

/// Nenhuma extração pode devolver vazio. Extrair zero e "não há divergência" seriam
/// indistinguíveis, e o gate passaria sem ter verificado nada.
fn nao_vazio(v: Vec<String>, o_que: &str) -> Vec<String> {
    assert!(
        !v.is_empty(),
        "extraí ZERO de `{o_que}` — o formato da fonte mudou e este gate deixou de verificar \
         o que diz que verifica. Um gate que passa sem correr e pior que um gate que falha."
    );
    v
}

/// O TypeScript emite cada valor como `"valor"`; procuramos com as aspas para que
/// `not_armed` não case dentro de `not_armed_extra`.
fn contem(ts: &str, valor: &str) -> bool {
    ts.contains(&format!("\"{valor}\""))
}

// ── 1. O artefacto versionado está sincronizado ──────────────────────────────

/// **O `.ts` versionado é byte a byte o que o gerador produz.**
///
/// Apanha as duas metades do mesmo defeito: alguém editou o `.ts` à mão, ou alguém mudou o
/// Rust e não regenerou. É o gate que sustenta a decisão do ADR-0016 — sem ele, "React" e
/// "sem enum paralelo" seriam incompatíveis.
#[test]
fn o_typescript_versionado_e_exatamente_o_gerado() {
    let gerado = gerar_typescript();
    if gerado != TS_VERSIONADO {
        let g: Vec<&str> = gerado.lines().collect();
        let v: Vec<&str> = TS_VERSIONADO.lines().collect();
        // `.lines()` aceita `\n` e `\r\n`: se nenhuma linha diverge, a diferença está só nos
        // fins de linha — o checkout com autocrlf no Windows (TD-021), não o conteúdo.
        let Some(primeira) = (0..g.len().max(v.len())).find(|&i| g.get(i) != v.get(i)) else {
            panic!(
                "o contrato versionado DIVERGE do Rust, mas a diferença está só nos fins de \
                 linha (CRLF vs LF).\n  \
                 O conteúdo coincide linha a linha. Causa provável: checkout com autocrlf; o \
                 .gitattributes fixa `crates/led-console-bin/contract/*.ts text eol=lf`."
            );
        };
        panic!(
            "o contrato versionado DIVERGE do Rust.\n\
             \n  primeira diferenca na linha {}:\n\
             \n  Rust gera : {:?}\n  ficheiro  : {:?}\n\
             \n  Se mudou o Rust: regenere com\n    \
             cargo run -p led-console-bin --example gerar_contrato\n  \
             Se editou o .ts a mao: nao o faca — o Rust e a fonte de verdade (ADR-0027).",
            primeira + 1,
            g.get(primeira),
            v.get(primeira),
        );
    }
}

// ── 2. Nada do Rust falta no TypeScript (caminho B) ──────────────────────────

/// **Todo estado da UI que existe no Rust existe no contrato.**
///
/// Lê o `match` de `EstadoUi::as_str` — que o compilador mantém exaustivo — em vez de
/// `EstadoUi::ALL`, que é uma lista à mão e pode ficar para trás.
#[test]
fn nenhum_estado_do_rust_falta_no_typescript() {
    let do_rust = nao_vazio(valores_do_match(&TRUTH_RS, "EstadoUi"), "EstadoUi::as_str");
    for v in &do_rust {
        assert!(
            contem(TS_VERSIONADO, v),
            "o estado `{v}` existe no Rust e NAO esta no contrato TypeScript.\n  \
             Provavel causa: variante nova no enum, esquecida em `EstadoUi::ALL`.\n  \
             O gerador nao a viu; este gate viu, porque le a fonte."
        );
    }
    assert!(do_rust.len() >= 9, "esperava >= 9 estados, extrai {}", do_rust.len());
}

/// **Todo elo da cadeia de evidência existe no contrato.**
#[test]
fn nenhum_elo_do_rust_falta_no_typescript() {
    let do_rust = nao_vazio(valores_do_match(&TRUTH_RS, "Elo"), "Elo::as_str");
    for v in &do_rust {
        assert!(contem(TS_VERSIONADO, v), "o elo `{v}` existe no Rust e falta no contrato");
    }
    assert!(do_rust.len() >= 5, "esperava >= 5 elos, extrai {}", do_rust.len());
}

/// **Todo estado do daemon existe no contrato.** (`led-daemon` está congelado — por isso a
/// leitura é do texto, e não de uma anotação que teria de lá ser posta.)
#[test]
fn nenhum_estado_do_daemon_falta_no_typescript() {
    let do_rust = nao_vazio(valores_do_match(&DAEMON_RS, "State"), "State::as_str");
    for v in &do_rust {
        assert!(contem(TS_VERSIONADO, v), "o estado do daemon `{v}` falta no contrato");
    }
    assert!(do_rust.len() >= 8, "esperava >= 8 estados, extrai {}", do_rust.len());
}

/// **Nenhum código de erro perde informação ao atravessar.**
///
/// Cobre os dois conjuntos: os do protocolo (`const` em `proto::code`) e os de recusa do
/// runtime (`match` de `Rejected::code`). Um código que o backend emite e o contrato não
/// conhece torna-se, no frontend, um erro sem nome.
#[test]
fn nenhum_codigo_de_erro_do_rust_falta_no_typescript() {
    let protocolo = nao_vazio(valores_das_consts(&PROTO_RS), "proto::code");
    for v in &protocolo {
        assert!(
            contem(TS_VERSIONADO, v),
            "o codigo de protocolo `{v}` existe no Rust e falta no contrato TypeScript"
        );
    }

    let runtime = nao_vazio(valores_do_match(&DAEMON_RS, "Rejected"), "Rejected::code");
    for v in &runtime {
        assert!(
            contem(TS_VERSIONADO, v),
            "o codigo de recusa `{v}` atravessa VERBATIM (GS1.6) e falta no contrato"
        );
    }
    assert!(protocolo.len() >= 9 && runtime.len() >= 7, "cobertura menor que a esperada");
}

/// **Toda rota da superfície existe no contrato, e nenhuma inventada aparece nele.**
///
/// Os dois sentidos: uma rota que o console serve e o cliente não conhece é uma
/// funcionalidade morta; uma rota que o cliente conhece e o console não serve é um **comando
/// inexistente** — um 404 em produção, escrito com confiança.
#[test]
fn as_rotas_do_contrato_sao_exatamente_as_do_console() {
    let do_rust = nao_vazio(caminhos_das_rotas(&SURFACE_RS), "ROTAS");
    for c in &do_rust {
        assert!(contem(TS_VERSIONADO, c), "a rota `{c}` existe no console e falta no contrato");
    }
    // E o sentido inverso: nenhum `caminho: "/api/..."` no TS que o Rust não sirva.
    for linha in TS_VERSIONADO.lines().filter(|l| l.contains("caminho: \"")) {
        let i = linha.find("caminho: \"").unwrap() + 10;
        let resto = &linha[i..];
        let caminho = &resto[..resto.find('"').unwrap()];
        assert!(
            do_rust.iter().any(|c| c == caminho),
            "o contrato declara a rota `{caminho}`, que o console NAO serve — \
             um comando inexistente no cliente"
        );
    }
}

/// **Todo campo que o `status` põe no fio existe no contrato.**
///
/// Caminho B para o corpo de `/api/state`: extrai os nomes do arm `Cmd::Status` de
/// `server.rs` — o **produtor real** — e confronta-os com o TypeScript gerado.
///
/// Sem isto, um campo acrescentado ao `Snapshot` e ao `Cmd::Status` sairia em falta do
/// contrato, e o frontend leria `undefined` num campo que o backend enviou. O gerador
/// sozinho não o apanharia: ele emite o que lhe escreveram, e o ficheiro versionado —
/// gerado pelo mesmo caminho — concordaria com a omissão.
#[test]
fn nenhum_campo_do_status_falta_no_contrato() {
    // O arm começa em `Cmd::Status =>` e acaba no arm seguinte.
    let arm = SERVER_RS
        .split("Cmd::Status =>")
        .nth(1)
        .expect("o arm `Cmd::Status` tem de existir em server.rs")
        .split("Cmd::")
        .next()
        .expect("corpo do arm");

    // Cada campo é o 1.º elemento de um tuplo, e aparece em **duas** formas no código:
    // `("nome", valor)` numa linha, e `"nome",` sozinho quando o tuplo é multi-linha (é o
    // caso do `show_id`). A 1.ª versão deste gate só apanhava a primeira forma e extraía 4
    // de 5 campos — passava a verificar menos do que dizia. Foi o `assert` de contagem
    // abaixo que o apanhou, e é por isso que ele existe.
    let campos: Vec<String> = arm
        .lines()
        .filter_map(|l| {
            let t = l.trim().trim_start_matches('(');
            let resto = t.strip_prefix('"')?;
            let fim = resto.find('"')?;
            // Só conta se for mesmo o 1.º elemento de um tuplo: `"nome",`
            resto[fim + 1..].trim_start().starts_with(',').then(|| resto[..fim].to_string())
        })
        .collect();

    let campos = nao_vazio(campos, "campos do Cmd::Status");
    for c in &campos {
        assert!(
            TS_VERSIONADO.contains(&format!("readonly {c}:")),
            "o campo `{c}` e escrito no fio por `Cmd::Status` e NAO esta no contrato \
             TypeScript. Um campo que o backend envia e o contrato desconhece chega ao \
             frontend como `undefined`."
        );
    }
    assert!(
        campos.len() >= 5,
        "esperava pelo menos os 5 campos do snapshot, extrai {}: {campos:?}",
        campos.len()
    );

    // E o envelope, que vem do `ok_line` e não do arm.
    for c in ["v", "id", "ok"] {
        assert!(
            TS_VERSIONADO.contains(&format!("readonly {c}:")),
            "o envelope do IPC v1 tem `{c}`, e o contrato tem de o descrever"
        );
    }
}

/// **Toda forma de evento que o daemon emite existe no contrato.**
///
/// Caminho B para o SSE: extrai os literais `"event":"..."` de `event_to_json` — o produtor
/// real — e confronta-os com a união gerada.
///
/// Uma forma nova no daemon que não chegue ao contrato faz o frontend cair no ramo que não
/// existe: o `switch` compila (a união não a conhece) e o evento é **silenciosamente
/// ignorado**. É pior que um erro, porque não aparece em lado nenhum.
#[test]
fn nenhuma_forma_de_evento_falta_no_contrato() {
    // Normalizado como os `static` do topo.
    let journal_rs = include_str!("../../led-daemon-bin/src/journal.rs").replace("\r\n", "\n");

    let corpo = journal_rs
        .split("pub fn event_to_json")
        .nth(1)
        .expect("`event_to_json` tem de existir")
        .split("\npub fn ")
        .next()
        .expect("corpo da funcao");

    // Cada forma escreve `"event":"nome"` no seu literal de formato.
    //
    // O `event_to_json` usa *raw strings* (`r#"…"#`), portanto no ficheiro as aspas NAO
    // estao escapadas. A 1.ª versao deste gate procurava `\"event\":\"` e extraia ZERO —
    // e teria passado com um laco vazio se o `nao_vazio` nao existisse. E o KB-012 na sua
    // forma mais barata, e foi a guarda que o apanhou.
    let formas: Vec<String> = corpo
        .match_indices("\"event\":\"")
        .filter_map(|(i, m)| {
            let resto = &corpo[i + m.len()..];
            let fim = resto.find('"')?;
            Some(resto[..fim].to_string())
        })
        .filter(|f| !f.is_empty())
        .collect();

    let formas = nao_vazio(formas, "formas de evento em event_to_json");
    for f in &formas {
        assert!(
            TS_VERSIONADO.contains(&format!("event: \"{f}\"")),
            "o evento `{f}` e emitido por `event_to_json` e NAO esta na uniao do contrato. \
             O frontend ignora-o em silencio — nem sequer da erro."
        );
    }
    assert_eq!(
        formas.len(),
        7,
        "esperava as 7 formas do `Event` do ADR-0023, extrai {}: {formas:?}",
        formas.len()
    );
}

/// **As causas e os códigos de falha também não podem divergir.**
#[test]
fn causas_e_codigos_de_falha_batem_com_o_runtime() {
    for c in nao_vazio(valores_do_match(&DAEMON_RS, "PositionCause"), "PositionCause::as_str") {
        assert!(contem(TS_VERSIONADO, &c), "a causa `{c}` existe no Rust e falta no contrato");
    }
    for c in nao_vazio(valores_do_match(&DAEMON_RS, "FaultCode"), "FaultCode::as_str") {
        assert!(
            contem(TS_VERSIONADO, &c),
            "o codigo de falha `{c}` existe no Rust e falta no contrato"
        );
    }
}

/// **`show_id` é anulável, e isso é semântica — não conveniência.**
///
/// O Rust tem `Option<u64>` e o fio escreve `null` quando não há show. `number | null`
/// preserva a distinção; `number` sozinho obrigaria o frontend a inventar um sentinela, e
/// `0` é um `ShowId` legítimo.
#[test]
fn show_id_nulavel_sobrevive_ate_ao_contrato() {
    assert!(
        SERVER_RS.contains("s.show_id.map(|i| i.to_string()).unwrap_or_else(|| \"null\".into())"),
        "o produtor mudou a forma como escreve `show_id`; este gate ficou desatualizado"
    );
    assert!(
        TS_VERSIONADO.contains("readonly show_id: number | null;"),
        "`show_id` tem de ser `number | null` — `null` e SEM SHOW, nunca 0"
    );
}

// ── 3. A semântica de opcional sobrevive ─────────────────────────────────────

/// **`Option<T>` atravessa como `| null` explícito, nunca como campo ausente.**
///
/// A distinção é semântica e já tem histórico: `stale_ms()` devolve `Option<u64>`
/// precisamente para que "nunca houve instantâneo" não se confunda com "idade zero"; e
/// `"id": null` é a recusa não-atribuível, que os clientes distinguem de um evento pela
/// **presença da chave**. Um contrato que emitisse `staleMs?: number` apagaria as duas.
#[test]
fn os_opcionais_mantem_a_semantica_de_nulo() {
    for (campo, esperado) in
        [("staleMs", "staleMs: number | null"), ("dado", "dado: T | null"), ("id", "id: number | null")]
    {
        assert!(
            TS_VERSIONADO.contains(esperado),
            "o campo opcional `{campo}` perdeu a semantica: esperava `{esperado}`.\n  \
             `T | null` e `campo?: T` NAO sao a mesma coisa — um campo ausente e um campo a \
             null sao indistinguiveis para quem le com `?.`"
        );
        assert!(
            !TS_VERSIONADO.contains(&format!("{campo}?:")),
            "`{campo}?:` torna o campo OPCIONAL em vez de nulavel — perde a distincao"
        );
    }
}

/// **O ficheiro declara-se gerado.** Sem esta marca, a próxima pessoa edita-o de boa-fé.
#[test]
fn o_artefacto_diz_que_e_gerado_e_como_o_regenerar() {
    assert!(TS_VERSIONADO.contains("GERADO"), "o cabecalho tem de dizer que e gerado");
    assert!(
        TS_VERSIONADO.contains("NAO EDITAR") || TS_VERSIONADO.contains("NÃO EDITAR"),
        "o cabecalho tem de proibir a edicao manual"
    );
    assert!(
        TS_VERSIONADO.contains("gerar_contrato"),
        "o cabecalho tem de dizer QUAL o comando que regenera"
    );
}

/// O gerador é **determinístico** — senão o gate do ficheiro versionado seria instável e
/// alguém acabaria por o desligar.
#[test]
fn o_gerador_e_deterministico() {
    assert_eq!(gerar_typescript(), gerar_typescript());
}

// ── Caminho B para os ARGUMENTOS dos comandos (ADR-0027, Emenda 2) ───────────

/// Extrai os campos de uma variante do `enum Cmd` a partir do **texto-fonte** de
/// `proto.rs` — o produtor real, não uma cópia.
fn campos_da_variante(variante: &str) -> Vec<String> {
    let corpo = PROTO_RS
        .split("pub enum Cmd {")
        .nth(1)
        .expect("o `enum Cmd` tem de existir em proto.rs")
        .split("\n}")
        .next()
        .expect("corpo do enum");

    let linha = corpo
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with(&format!("{variante} {{")))
        .unwrap_or_else(|| panic!("a variante `{variante}` nao esta no `enum Cmd`"));

    let dentro = linha
        .split_once('{')
        .and_then(|(_, r)| r.rsplit_once('}'))
        .map(|(d, _)| d)
        .expect("chavetas da variante");

    dentro
        .split(',')
        .filter_map(|p| p.split_once(':').map(|(n, _)| n.trim().to_string()))
        .filter(|n| !n.is_empty())
        .collect()
}

/// **Todo argumento que o browser pode enviar existe no contrato.**
///
/// A Phase 1.1 fechou a segunda fonte de verdade do lado da **resposta**; esta fecha-a do
/// lado do **envio**, que é a direcção que ninguém tinha olhado.
///
/// Cobre só o que a superfície expõe: `hello`, `subscribe`, `ping` e `shutdown` estão em
/// `NUNCA_EXPOSTOS`, e descrever argumentos de comandos que o browser não pode enviar
/// alargaria o contrato para lá desta fronteira.
#[test]
fn nenhum_argumento_de_comando_exposto_falta_no_contrato() {
    // (variante do `enum Cmd`, comando no fio, interface no TypeScript)
    const EXPOSTOS: &[(&str, &str, &str)] =
        &[("Load", "load", "ArgsLoad"), ("Seek", "seek", "ArgsSeek")];

    for (variante, cmd, interface) in EXPOSTOS {
        // Premissa verificada, não assumida: o comando é mesmo servido pela superfície.
        assert!(
            led_console_bin::surface::ROTAS.iter().any(|r| r.cmd_ipc == Some(*cmd)),
            "`{cmd}` nao esta em ROTAS — este gate estaria a exigir o contrato de um \
             comando que o browser nao pode enviar"
        );

        let campos =
            nao_vazio(campos_da_variante(variante), &format!("campos de Cmd::{variante}"));
        assert!(
            TS_VERSIONADO.contains(&format!("export interface {interface} {{")),
            "o comando `{cmd}` leva argumentos e o contrato nao tem `{interface}`. Sem ele \
             a UI escreve a forma do pedido a mao — a segunda fonte de verdade do §15."
        );

        // O bloco da interface, para um campo homónimo noutra interface não a satisfazer.
        let bloco = TS_VERSIONADO
            .split(&format!("export interface {interface} {{"))
            .nth(1)
            .expect("bloco da interface")
            .split('}')
            .next()
            .expect("fim do bloco");

        for c in &campos {
            assert!(
                bloco.contains(&format!("readonly {c}:")),
                "`Cmd::{variante}` leva o argumento `{c}` e ele NAO esta em `{interface}`. \
                 Um argumento que o daemon exige e o contrato desconhece chega ao fio em \
                 falta, e o daemon recusa com `invalid_args` sem a UI saber porque."
            );
        }
    }
}

/// **Controlo negativo: o que NÃO é exposto não ganha tipo.**
///
/// Sem isto, o gate acima ficaria satisfeito com um contrato que descrevesse *tudo* — e o
/// contrato deixaria de ser a **fronteira** para passar a ser o modelo de domínio, que é
/// precisamente o que a decisão 2 do ADR-0027 recusa.
#[test]
fn os_comandos_nunca_expostos_nao_ganham_tipo_de_argumentos() {
    for (cmd, _) in led_console_bin::surface::NUNCA_EXPOSTOS {
        let nome = format!("Args{}{}", cmd[..1].to_uppercase(), &cmd[1..]);
        assert!(
            !TS_VERSIONADO.contains(&format!("export interface {nome} {{")),
            "`{cmd}` esta em NUNCA_EXPOSTOS e o contrato descreve `{nome}`. O contrato e a \
             fronteira, nao o modelo de dominio (ADR-0027 decisao 2)."
        );
    }
}

/// **Os campos ANINHADOS de `outputs` também têm caminho B** (ADR-0029 §8).
///
/// O gate acima extrai só os nomes de **topo** do arm `Cmd::Status`, e ali `outputs` é um
/// tuplo como qualquer outro — passa. Mas os nomes de **dentro** de cada entrada (`addr`,
/// `frames`, `errors`) nascem noutro sítio, `outputs_json`, e ficariam sem guarda nenhuma:
/// renomear `frames` para `sent` no produtor divergiria do TypeScript em silêncio, e o
/// frontend leria `undefined` num campo que o backend envia.
///
/// É a mesma lacuna que o `EstadoDoDaemon` tinha antes do caminho B existir — um nível abaixo.
#[test]
fn os_campos_de_cada_saida_existem_no_contrato() {
    let corpo = SERVER_RS
        .split("pub fn outputs_json")
        .nth(1)
        .expect("`outputs_json` tem de existir em server.rs — é o produtor destes nomes")
        .split("\npub fn ")
        .next()
        .expect("corpo da funcao");
    // Só código: um comentário pode citar um nome legitimamente ao explicá-lo.
    let corpo: String = codigo(corpo).collect::<Vec<_>>().join("\n");

    // Cada chave aparece como `"nome":` dentro do literal de formato.
    let mut campos: Vec<String> = Vec::new();
    let mut resto = corpo.as_str();
    while let Some(i) = resto.find("\":") {
        if let Some(j) = resto[..i].rfind('"') {
            let nome = &resto[j + 1..i];
            if !nome.is_empty() && nome.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                campos.push(nome.to_string());
            }
        }
        resto = &resto[i + 2..];
    }

    let campos = nao_vazio(campos, "campos de `outputs_json`");
    for c in &campos {
        assert!(
            TS_VERSIONADO.contains(&format!("readonly {c}:")),
            "o campo `{c}` de cada saida e escrito no fio por `outputs_json` e NAO esta no \
             contrato TypeScript. O gate de topo nao o apanha: ali `outputs` e um campo so."
        );
    }
    assert!(
        campos.len() >= 3,
        "esperava pelo menos `addr`, `frames` e `errors`, extrai {}: {campos:?}",
        campos.len()
    );
}
