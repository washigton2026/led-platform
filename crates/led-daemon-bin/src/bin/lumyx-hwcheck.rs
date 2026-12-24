//! GS4.5 — `lumyx-hwcheck`: mede o que o olho não vê.
//!
//! Executa contra hardware real as etapas do GS4.5 que **exigem número**: alcance, latência,
//! jitter, aceitação de cada protocolo, gap de heartbeat e recuperação de queda de cabo.
//!
//! # Nenhuma segunda implementação
//!
//! Não há aqui um socket DDP, um serializador ou um descobridor novo: usa o
//! [`OutputManager`] do daemon, o `ArtPoll` do `led-protocols` e o `HardwareProfile` do
//! catálogo. O que este binário acrescenta é **cronometragem e veredito** — se ele passar e o
//! daemon falhar, um dos dois está a falar com hardware diferente, e isso seria o defeito.
//!
//! # O que faz quando não há rig
//!
//! **Reprova com código 2.** Não produz zeros, não produz médias de zero amostras, e nenhuma
//! linha do relatório diz `PASS`. Ver [`led_daemon_bin::hwcheck`].

// TD-040 (accept v4): os sockets só abrem nos pontos autorizados; o gate conta cada `expect`.
#![forbid(unsafe_code)] // TD-040 adenda 6 rev. 3 (P-c3, requisito B): nenhum `unsafe` nesta raiz de produção
#![deny(clippy::disallowed_types, clippy::disallowed_methods)]

use led_core::{LogicalFrame, PixelColor};
use led_daemon_bin::hwcheck::{Amostras, Relatorio, Saida, Veredito};
use led_daemon_bin::{profile_by_name, OutputConfig, OutputManager};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::time::{Duration, Instant};

const USAGE: &str = "\
lumyx-hwcheck — medição de hardware do GS4.5

USO:
    lumyx-hwcheck <IP>... --profile <PRESET> [OPÇÕES]

    <IP> é REPETÍVEL: um por nó, com a mesma sintaxe do `--output` do daemon
    (`IP[@UNIVERSO]`). Cada alvo é medido e reportado SEPARADAMENTE — os
    vereditos nunca são somados, senão um nó morto ficaria indistinguível de
    um nó vivo.

OPÇÕES:
    --profile PRESET   Preset do HardwareProfile (obrigatório)
    --pixels N         Pixels do nó (padrão: o max_pixels do preset)
    --amostras N       Amostras de ArtPoll para latência/jitter (padrão: 20)
    --out CAMINHO      Escreve o relatório Markdown neste ficheiro
    --cabo             Etapa interativa: pede para desligar e religar o cabo
    -h, --help

CÓDIGOS DE SAÍDA:
    0  tudo medido e aprovado, em TODOS os alvos
    1  alguma etapa MEDIDA reprovou, em qualquer alvo
    2  alguma etapa NÃO foi medida — nenhuma conclusão sobre o rig é possível

    Com vários alvos a hierarquia é a mesma da etapa: reprovar vence não-medir,
    que vence aprovar. Um nó reprovado reprova o rig.

NOTA:
    Sem hardware na rede, o código de saída é 2 e nenhuma etapa diz PASS.
    Isso é o comportamento correto, não uma avaria do harness.
";

/// Limites do `LUMYX_GOSL` e do ADR-0005, escritos onde o veredito é dado.
const GAP_CRITICO_MS: f64 = 2_400.0;
/// O jitter medido na bancada WiFi em 2026-07-20, que confirmou o ADR-0005. Ethernet tem de
/// ser **ordens de grandeza** melhor; 5 ms é folgado e ainda assim 6× melhor que o WiFi.
const JITTER_MAX_MS: f64 = 5.0;
const WIFI_JITTER_HISTORICO_MS: f64 = 31.0;

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    // **N alvos, por ordem.** O rig tem cinco; o instrumento tinha um (ADR-0029, achado D3).
    let mut ips: Vec<String> = Vec::new();
    let (mut preset, mut pixels, mut out) = (None::<String>, None::<usize>, None::<String>);
    let (mut amostras, mut cabo) = (20u32, false);

    let mut i = 0;
    while i < argv.len() {
        // Copiar o argumento **antes** de criar o closure: ele empresta `i` mutavelmente.
        let a = argv[i].clone();
        let mut valor = |n: &str| -> String {
            i += 1;
            argv.get(i).cloned().unwrap_or_else(|| {
                eprintln!("erro: {n} exige um valor");
                std::process::exit(2);
            })
        };
        match a.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return;
            }
            "--profile" => preset = Some(valor("--profile")),
            "--pixels" => pixels = valor("--pixels").parse().ok(),
            "--amostras" => amostras = valor("--amostras").parse().unwrap_or(20),
            "--out" => out = Some(valor("--out")),
            "--cabo" => cabo = true,
            outro if outro.starts_with('-') => {
                eprintln!("erro: opção desconhecida {outro}\n\n{USAGE}");
                std::process::exit(2);
            }
            outro => ips.push(outro.to_string()),
        }
        i += 1;
    }

    let Some(preset) = preset else {
        eprintln!("erro: falta --profile\n\n{USAGE}");
        std::process::exit(2);
    };
    if ips.is_empty() {
        // Zero alvos nao e "nada a medir": e um harness que nao correu (KB-012).
        eprintln!("erro: e preciso pelo menos um <IP>\n\n{USAGE}");
        std::process::exit(2);
    }
    let perfil = match profile_by_name(&preset) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("erro: {e}");
            std::process::exit(2);
        }
    };
    let px = pixels.unwrap_or(perfil.limits.max_pixels as usize);
    // **Um relatório por alvo, nunca agregados.** Cinco nós medidos e somados diriam
    // "houve um problema" sem dizer em qual — que é exactamente o que o ADR-0029 §5 e §8
    // existem para impedir. O perfil é UM para todo o rig (§3): cinco nós do mesmo preset
    // partilham-no por construção.
    let mut relatorios: Vec<Relatorio> = Vec::new();
    for (n, ip) in ips.iter().enumerate() {
        if ips.len() > 1 {
            println!("\n====== alvo {}/{} - {ip} ======", n + 1, ips.len());
        }
        let r = medir_alvo(ip, &perfil, &preset, px, amostras, cabo);
        println!("{r}");
        relatorios.push(r);
    }

    if let Some(caminho) = &out {
        // Um relatorio por alvo, concatenados **sem fusao**: cada bloco continua a ser o
        // relatorio completo daquele no, com o seu proprio veredito.
        let md: String =
            relatorios.iter().map(|r| r.markdown()).collect::<Vec<_>>().join("\n---\n\n");
        match std::fs::write(caminho, md) {
            Ok(()) => println!("\nrelatorio ({} alvo(s)): {caminho}", relatorios.len()),
            Err(e) => eprintln!("aviso: nao consegui escrever {caminho}: {e}"),
        }
    }

    // **A hierarquia do rig e a mesma da etapa**: reprovar vence nao-medir, que vence
    // aprovar. Um no reprovado reprova o rig; um no nao medido impede a conclusao.
    let saida = if relatorios.iter().any(|r| r.saida() == Saida::Reprovou) {
        Saida::Reprovou
    } else if relatorios.iter().any(|r| r.saida() == Saida::Incompleto) {
        Saida::Incompleto
    } else {
        Saida::TudoAprovado
    };
    if saida == Saida::Incompleto {
        eprintln!(
            "\nINCOMPLETO: ha etapas NAO MEDIDAS. Isto nao diz nada sobre o rig — \
             nao registe como validacao."
        );
    }
    std::process::exit(saida as i32);
}

/// Os nomes das etapas são `&'static str` no relatório; este mapa evita alocar nomes dinâmicos
/// que depois não casariam entre execuções.
fn nome_estatico(proto: &str) -> &'static str {
    match proto {
        "DDP" => "protocolo:ddp",
        "Art-Net" => "protocolo:artnet",
        _ => "protocolo:sacn",
    }
}

/// Mede latência de ida-e-volta por ArtPoll. Devolve as amostras e, se falhar, o porquê.
#[expect(clippy::disallowed_types, clippy::disallowed_methods, reason = "TD-040: ArtPoll RTT, fora do âmbito (accept-v2 §3.3)")]
fn medir_artpoll(alvo: Ipv4Addr, n: u32) -> (Amostras, String) {
    let sock = match UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) {
        Ok(s) => s,
        Err(e) => return (Amostras::default(), format!("nao consegui abrir socket: {e}")),
    };
    if let Err(e) = sock.set_read_timeout(Some(Duration::from_millis(500))) {
        return (Amostras::default(), format!("timeout: {e}"));
    }
    let mut poll = [0u8; led_protocols::ART_POLL_LEN];
    led_protocols::build_art_poll(&mut poll);
    // Porta do Art-Net (IANA 6454): identidade do protocolo, não do nó (GS4.4).
    let destino = SocketAddr::from((alvo, 6454));

    let mut amostras = Amostras::default();
    let mut ultimo_erro = String::from("nenhuma resposta a ArtPoll");
    for _ in 0..n {
        let t0 = Instant::now();
        if let Err(e) = sock.send_to(&poll, destino) {
            ultimo_erro = format!("envio de ArtPoll falhou: {e}");
            continue;
        }
        let mut buf = [0u8; 1024];
        match sock.recv_from(&mut buf) {
            Ok((len, origem)) => {
                let ok = led_protocols::parse_art_poll_reply(&buf[..len])
                    .map(|r| r.ip == alvo)
                    .unwrap_or(false);
                if ok {
                    amostras.push(t0.elapsed().as_secs_f64() * 1000.0);
                } else {
                    // Resposta de outro nó não conta como resposta deste — é a mesma regra do
                    // controle negativo da descoberta (RT-003).
                    ultimo_erro = format!("resposta de {origem}, que nao e o alvo");
                }
            }
            Err(e) => ultimo_erro = format!("sem resposta: {e}"),
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    (amostras, ultimo_erro)
}

/// Lê `/json/info` do WLED por HTTP 1.0 — std puro, sem dependência nova.
///
/// # Porque não é um `read_to_string`
///
/// O WLED 16.0.1 responde `HTTP/1.0 200 OK` com o corpo completo e **deixa a ligação aberta**.
/// Um `read_to_string`, que lê até EOF, fica preso até ao read timeout, recebe `WouldBlock`
/// (`os error 35`) e — o que importa — **descarta o que já tinha lido**. O corpo chegava e era
/// deitado fora, e todas as etapas que dependem desta leitura diziam `NAO MEDIDO` contra um nó
/// vivo. Medido: 1225 bytes recebidos, resposta completa, e mesmo assim erro.
///
/// Por isso lemos por `Content-Length`: um timeout com a resposta **já completa** é fim de
/// resposta, não falha. Um timeout com a resposta **incompleta** continua a ser falha — essa
/// distinção é o ponto todo, senão voltávamos a não saber se o nó respondeu.
#[expect(clippy::disallowed_types, clippy::disallowed_methods, reason = "TD-040: HTTP de monitorização ao /json/info (accept-v2 §3.3); o lumyx-hwcheck está no TD-041")]
fn ler_json_info(alvo: Ipv4Addr) -> Result<String, String> {
    let mut s = TcpStream::connect_timeout(
        &SocketAddr::from((alvo, 80)),
        Duration::from_millis(1_500),
    )
    .map_err(|e| format!("HTTP {alvo}:80 inacessivel: {e}"))?;
    s.set_read_timeout(Some(Duration::from_millis(500))).ok();
    s.write_all(format!("GET /json/info HTTP/1.0\r\nHost: {alvo}\r\n\r\n").as_bytes())
        .map_err(|e| format!("envio HTTP falhou: {e}"))?;

    let limite = Instant::now() + Duration::from_millis(2_000);
    let mut bruto: Vec<u8> = Vec::new();
    let mut buf = [0u8; 2048];
    let mut erro_leitura: Option<String> = None;
    while Instant::now() < limite {
        match s.read(&mut buf) {
            Ok(0) => break, // EOF: o servidor fechou, temos tudo o que havia
            Ok(n) => {
                bruto.extend_from_slice(&buf[..n]);
                if resposta_completa(&bruto) {
                    break;
                }
            }
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                if resposta_completa(&bruto) {
                    break;
                }
                erro_leitura = Some(format!("leitura HTTP falhou: {e}"));
            }
            Err(e) => return Err(format!("leitura HTTP falhou: {e}")),
        }
    }

    let texto = String::from_utf8_lossy(&bruto).into_owned();
    match texto.split_once("\r\n\r\n") {
        Some((_, corpo)) if !corpo.is_empty() => Ok(corpo.to_string()),
        // Sem corpo é indistinguível de não ter lido nada: reporta o erro que travou a leitura,
        // se houve um, para não transformar um timeout numa resposta vazia legítima.
        _ => Err(erro_leitura.unwrap_or_else(|| "resposta HTTP sem corpo".into())),
    }
}

/// `true` quando o cabeçalho já terminou e o corpo tem o tamanho que o `Content-Length` anuncia.
///
/// Sem `Content-Length` não há como saber que a resposta acabou sem esperar pelo EOF, e nesse
/// caso devolve `false` — deixamos o timeout decidir, que é o comportamento antigo.
fn resposta_completa(bruto: &[u8]) -> bool {
    let texto = String::from_utf8_lossy(bruto);
    let Some((cab, corpo)) = texto.split_once("\r\n\r\n") else {
        return false;
    };
    let Some(len) = cab
        .lines()
        .find_map(|l| {
            l.split_once(':')
                .filter(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        })
        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
    else {
        return false;
    };
    corpo.len() >= len
}

fn campo(json: &str, chave: &str) -> Option<String> {
    let marca = format!("\"{chave}\":");
    let resto = json.split_once(&marca)?.1.trim_start();
    let fim = resto.find([',', '}']).unwrap_or(resto.len());
    Some(resto[..fim].trim().trim_matches('"').to_string())
}

fn resumo_info(json: &str) -> String {
    let g = |k: &str| campo(json, k).unwrap_or_else(|| "?".into());
    format!("ver {} · arch {} · freeheap {} · uptime {} s", g("ver"), g("arch"), g("freeheap"), g("uptime"))
}

/// **TD-040 / TD-041, opção (a) do proprietário (P3):** a saída do hwcheck também exige a prova de rede. Alvos todos
/// em loopback → `so_loopback`; senão, a guarda REAL. Sobre WiFi ativo (ou sonda falhada) o hwcheck RECUSA medir até o
/// TD-041 trazer a flag explícita de medição (origem `Medicao`).
fn abrir_com_prova(cfg: OutputConfig) -> Result<OutputManager, String> {
    let alvos = cfg.enderecos();
    let prova = match led_hal::SaidaAutorizada::so_loopback(&alvos) {
        Some(p) => p,
        None => {
            let (medido, prova) = led_hal::WifiBlockGuard::real().autorizar(&alvos).em_partes();
            prova.ok_or_else(|| format!("sem prova de rede ({medido:?}) — o hwcheck nao mede sobre WiFi ate ao TD-041"))?
        }
    };
    OutputManager::open(cfg, &prova).map_err(|e| e.to_string())
}

/// Envia frames reais e confirma **no próprio controlador** que foram aceites.
fn medir_aceitacao(
    perfil: &led_hardware_profile::HardwareProfile,
    spec: &str,
    alvo: Ipv4Addr,
    px: usize,
    proto: &str,
) -> Veredito {
    let cfg = match OutputConfig::resolve(perfil, spec, px) {
        Ok(c) => c,
        Err(e) => return Veredito::NaoMedido(format!("configuracao: {e}")),
    };
    let om = match abrir_com_prova(cfg) {
        Ok(o) => o,
        Err(e) => return Veredito::NaoMedido(format!("abrir saida: {e}")),
    };
    // Valor baixo de propósito: o ABL do WLED é a rede de segurança, não a primeira linha.
    let frame = LogicalFrame::new(vec![PixelColor { r: 64, g: 0, b: 0 }; px], 0);
    for _ in 0..40 {
        if let Err(e) = om.send(&frame) {
            return Veredito::Reprova(format!("envio falhou: {e:?}"));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    match ler_json_info(alvo) {
        Ok(j) => {
            let live = campo(&j, "live").as_deref() == Some("true");
            let lm = campo(&j, "lm").unwrap_or_default();
            let d = format!(
                "{} frames enviados, {} erros · live:{live} · lm:\"{lm}\"",
                om.stats().frames(),
                om.stats().errors()
            );
            // O `lm` do WLED é a evidência de aceitação adotada em 2026-07-23.
            if live && lm.to_lowercase().contains(&proto.to_lowercase().replace('-', "")) {
                Veredito::Passa(d)
            } else if live {
                Veredito::Reprova(format!("{d} — live mas com outro protocolo a mandar"))
            } else {
                Veredito::Reprova(format!("{d} — o controlador NAO aceitou (live:false)"))
            }
        }
        Err(e) => Veredito::NaoMedido(format!(
            "enviei {} frames, mas nao consigo confirmar aceitacao: {e}",
            om.stats().frames()
        )),
    }
}

/// Mede o **maior intervalo real** entre envios consecutivos ao longo de 6 s.
fn medir_heartbeat(
    perfil: &led_hardware_profile::HardwareProfile,
    spec: &str,
    px: usize,
) -> Veredito {
    let cfg = match OutputConfig::resolve(perfil, spec, px) {
        Ok(c) => c,
        Err(e) => return Veredito::NaoMedido(format!("configuracao: {e}")),
    };
    let om = match abrir_com_prova(cfg) {
        Ok(o) => o,
        Err(e) => return Veredito::NaoMedido(format!("abrir saida: {e}")),
    };
    let frame = LogicalFrame::new(vec![PixelColor { r: 64, g: 0, b: 0 }; px], 0);
    let periodo = perfil.transport.heartbeat_ms as u64;
    let t0 = Instant::now();
    let mut carimbos = Amostras::default();
    let mut erros = 0u32;
    while t0.elapsed() < Duration::from_secs(6) {
        match om.send(&frame) {
            Ok(()) => carimbos.push(t0.elapsed().as_secs_f64() * 1000.0),
            Err(_) => erros += 1,
        }
        std::thread::sleep(Duration::from_millis(periodo));
    }
    match carimbos.maior_intervalo() {
        Some(g) => {
            let d = format!(
                "periodo declarado {periodo} ms · maior intervalo real {g:.0} ms · {} envios · {erros} erros",
                carimbos.len()
            );
            if g < GAP_CRITICO_MS && erros == 0 {
                Veredito::Passa(d)
            } else {
                Veredito::Reprova(d)
            }
        }
        None => Veredito::NaoMedido("menos de dois envios: nao ha intervalo a medir".into()),
    }
}

/// Etapa interativa: o operador puxa o cabo, e o harness cronometra a recuperação.
fn medir_queda_de_cabo(
    perfil: &led_hardware_profile::HardwareProfile,
    spec: &str,
    alvo: Ipv4Addr,
    px: usize,
    info_antes: Option<&String>,
) -> Veredito {
    let cfg = match OutputConfig::resolve(perfil, spec, px) {
        Ok(c) => c,
        Err(e) => return Veredito::NaoMedido(format!("configuracao: {e}")),
    };
    let om = match abrir_com_prova(cfg) {
        Ok(o) => o,
        Err(e) => return Veredito::NaoMedido(format!("abrir saida: {e}")),
    };
    let uptime_antes: Option<u64> =
        info_antes.and_then(|j| campo(j, "uptime")).and_then(|v| v.parse().ok());

    println!("\n>>> DESLIGUE O CABO DE REDE AGORA. A medir por 60 s...");
    let frame = LogicalFrame::new(vec![PixelColor { r: 64, g: 0, b: 0 }; px], 0);
    let t0 = Instant::now();
    let (mut caiu_em, mut voltou_em) = (None::<f64>, None::<f64>);

    while t0.elapsed() < Duration::from_secs(60) {
        let t = t0.elapsed().as_secs_f64();
        let ok = om.send(&frame).is_ok() && ler_json_info(alvo).is_ok();
        match (caiu_em, voltou_em, ok) {
            (None, _, false) => {
                caiu_em = Some(t);
                println!("    queda detetada a {t:.1} s — RELIGUE O CABO");
            }
            (Some(_), None, true) => {
                voltou_em = Some(t);
                println!("    recuperado a {t:.1} s");
                break;
            }
            _ => {}
        }
        std::thread::sleep(Duration::from_millis(200));
    }

    let (Some(c), Some(v)) = (caiu_em, voltou_em) else {
        return Veredito::NaoMedido(format!(
            "nao observei ciclo completo em 60 s (queda: {caiu_em:?}, retorno: {voltou_em:?}) — \
             o cabo foi mesmo desligado?"
        ));
    };

    // Um reset do ESP32 invalida a etapa: recuperar reiniciando não é recuperar.
    let uptime_depois: Option<u64> =
        ler_json_info(alvo).ok().and_then(|j| campo(&j, "uptime")).and_then(|v| v.parse().ok());
    let d = format!(
        "queda a {c:.1} s · recuperado {:.1} s depois · uptime {:?} -> {:?}",
        v - c,
        uptime_antes,
        uptime_depois
    );
    match (uptime_antes, uptime_depois) {
        (Some(a), Some(b)) if b < a => {
            Veredito::Reprova(format!("{d} — o controlador REINICIOU (uptime regrediu)"))
        }
        (Some(_), Some(_)) => Veredito::Passa(d),
        _ => Veredito::NaoMedido(format!("{d} — sem uptime nao sei se houve reset")),
    }
}
/// **Mede UM alvo.** Extraída de `main` sem alterar uma linha da medição: o multi-nó do
/// ADR-0029 precisa de N vereditos, e agregá-los tornaria um nó morto indistinguível de um
/// nó vivo — a mesma razão pela qual a decisão D do §8 recusa somar `frames_sent`.
fn medir_alvo(
    ip: &str,
    perfil: &led_hardware_profile::HardwareProfile,
    preset: &str,
    px: usize,
    amostras: u32,
    cabo: bool,
) -> Relatorio {
    // `IP[@UNIVERSO]` — a **mesma** sintaxe do `--output` (ADR-0029 §7). O harness tem de
    // conseguir exprimir o universo, senão não pode medir Art-Net/sACN; e usar uma sintaxe
    // própria daria ao operador duas maneiras de dizer a mesma coisa.
    let (so_ip, universo) = match ip.rsplit_once('@') {
        Some((i, u)) => (i.to_string(), Some(u.to_string())),
        None => (ip.to_string(), None),
    };
    let alvo_v4: Ipv4Addr = match so_ip.parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("erro: `{so_ip}` não é um IPv4");
            std::process::exit(2);
        }
    };
    // A especificação que o `OutputConfig` recebe. **Sem omissão**: se o preset usa universos
    // e o operador não escreveu `@N`, o `resolve` recusa e diz porquê.
    let spec = match &universo {
        Some(u) => format!("{so_ip}@{u}"),
        None => so_ip.clone(),
    };

    let mut r = Relatorio {
        alvo: ip.to_string(),
        preset: preset.to_string(),
        ..Default::default()
    };

    // ── 1. Alcance, latência e jitter, por ArtPoll ────────────────────────────
    //
    // ArtPoll é o único **round-trip** que o LUMYX já fala: DDP e sACN são fire-and-forget e
    // não podem medir latência por definição. E não precisa de root, ao contrário do ICMP.
    let (lat, motivo) = medir_artpoll(alvo_v4, amostras);
    match (lat.media(), lat.jitter()) {
        (Some(m), Some(j)) => {
            let p99 = lat.percentil(99.0).unwrap_or(m);
            let d = format!(
                "{}/{} respostas · media {m:.2} ms · p99 {p99:.2} ms · jitter {j:.2} ms \
                 (WiFi 2026-07-20: {WIFI_JITTER_HISTORICO_MS} ms)",
                lat.len(),
                amostras
            );
            r.add(
                "alcance+latencia",
                "o no responde, e o caminho e estavel",
                "todas as amostras respondem · jitter < 5 ms",
                if lat.len() == amostras as usize && j < JITTER_MAX_MS {
                    Veredito::Passa(d)
                } else {
                    Veredito::Reprova(d)
                },
            );
        }
        _ => r.add(
            "alcance+latencia",
            "o no responde, e o caminho e estavel",
            "todas as amostras respondem · jitter < 5 ms",
            Veredito::NaoMedido(motivo),
        ),
    }

    // ── 2. Identidade do controlador, por HTTP ───────────────────────────────
    let info = ler_json_info(alvo_v4);
    match &info {
        Ok(j) => r.add(
            "controlador",
            "saber com que firmware se esta a falar",
            "responde /json/info com ver e freeheap",
            Veredito::Passa(resumo_info(j)),
        ),
        Err(e) => r.add(
            "controlador",
            "saber com que firmware se esta a falar",
            "responde /json/info com ver e freeheap",
            Veredito::NaoMedido(e.clone()),
        ),
    }

    // ── 3. Aceitação de cada protocolo ───────────────────────────────────────
    //
    // A evidência de aceitação é o `lm`/`live` do próprio WLED — mais forte que tcpdump
    // (precedente de 2026-07-23). Enviar sem confirmar seria medir o `sendto`, não o rig.
    for (proto, preset_do_proto) in
        [("DDP", "Ddp"), ("Art-Net", "ArtNet"), ("sACN", "Sacn")]
    {
        let esperado = format!("{:?}", perfil.capabilities.protocol);
        if esperado != preset_do_proto {
            r.add(
                nome_estatico(proto),
                "o no aceita este protocolo",
                "WLED reporta live:true e lm igual ao protocolo",
                Veredito::NaoMedido(format!(
                    "o preset `{preset}` declara {esperado}; para medir {proto} use o preset \
                     correspondente (o protocolo vem do HardwareProfile, GS4.4)"
                )),
            );
            continue;
        }
        let v = medir_aceitacao(perfil, &spec, alvo_v4, px, proto);
        r.add(
            nome_estatico(proto),
            "o no aceita este protocolo",
            "WLED reporta live:true e lm igual ao protocolo",
            v,
        );
    }

    // ── 4. Gap de heartbeat, medido no relógio de parede ─────────────────────
    //
    // **Só conta se o controlador estiver confirmado.** UDP é fire-and-forget: o `sendto`
    // para um IP inexistente tem sucesso local, e sem esta guarda o harness diria PASS
    // contra um rig ausente — mediria a cadência do *remetente*, não a do palco. Foi
    // exatamente isso que a primeira execução deste binário fez, e é a razão da guarda.
    r.add(
        "heartbeat",
        "o palco nunca fica mais de 2400 ms sem frame",
        "maior intervalo entre envios < 2400 ms, COM o controlador confirmado",
        match &info {
            Ok(_) => medir_heartbeat(perfil, &spec, px),
            Err(e) => {
                let local = medir_heartbeat(perfil, &spec, px);
                Veredito::NaoMedido(format!(
                    "cadencia local: {} — mas o controlador nao responde ({e}); \
                     isto mede o remetente, NAO o palco",
                    local.detalhe()
                ))
            }
        },
    );

    // ── 5. Queda de cabo e recuperação (exige o operador) ────────────────────
    r.add(
        "queda+recovery",
        "o sistema recupera de uma falha do meio fisico",
        "o envio volta a ter sucesso, e o no NAO reinicia (uptime monotonico)",
        if cabo {
            medir_queda_de_cabo(perfil, &spec, alvo_v4, px, info.as_ref().ok())
        } else {
            Veredito::NaoMedido(
                "etapa interativa: correr com --cabo, com o operador presente".into(),
            )
        },
    );

    r
}
