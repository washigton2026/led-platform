//! Ponto de entrada do daemon. Só CLI e cablagem — a lógica está na biblioteca, para que o
//! laço seja testável sem processo, sem relógio e sem sinais.

// TD-040 (accept v4): sem ponto autorizado neste binário — nenhum socket.
#![forbid(unsafe_code)] // TD-040 adenda 6 rev. 3 (P-c3, requisito B): nenhum `unsafe` nesta raiz de produção
#![forbid(clippy::disallowed_types, clippy::disallowed_methods)]

#[cfg(unix)]
use led_daemon::{ShowId, ShowRuntime};
#[cfg(unix)]
use led_daemon_bin::{
    descriptor_from_path, run, Config, ExitReason, Integrity, Journal, SystemPacer,
};
#[cfg(unix)]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(unix)]
use std::sync::Arc;

#[cfg(unix)]
const USAGE: &str = "\
led-daemon — processo de transporte do LUMYX (GS2)

USO:
    led-daemon <SHOW.lumyx> [OPÇÕES]

OPÇÕES:
    --tick-ms N           Período do tick em ms (padrão: 20)
    --max-ticks N         Encerra após N ticks (padrão: corre até pedirem)
    --log CAMINHO         Acrescenta o journal a um ficheiro (além do stdout)
    --assume-integrity    O operador AFIRMA que o artefato está íntegro.
                          NÃO é verificação — nenhum hash é recomputado, e o
                          journal regista que foi afirmado. Sem isto o pré-voo
                          reprova e o daemon não toca.
    --assume-no-wifi      O operador AFIRMA que não há WiFi ativo quando a
                          sonda de rede de uma plataforma SUPORTADA falhou
                          (TD-029). Sem isto, sonda falhada = output BLOQUEADO.
                          Por execução, só aqui — nunca por omissão nem por
                          ficheiro. NÃO desbloqueia WiFi ativo. Cada pré-voo
                          que a use (incl. cada `load` por IPC) fica no journal.
    --output IP[:PORTA]   Endereço do controlador. EXIGE --profile. Aceita
                          também `proto://IP`, mas o esquema tem de CONCORDAR
                          com o protocolo do preset — o profile é que manda.
                          Sem esta opção nenhum frame deixa o processo, e o
                          pré-voo de rede/dispositivos é VACUOSO.
                          REPETÍVEL: um --output por nó, e a ORDEM decide que
                          fatia do show vai para cada um. A repartição deriva
                          do max_pixels do preset — o primeiro nó recebe o
                          início do show. Todos os nós partilham o MESMO
                          --profile: um rig de perfis mistos é recusado, não
                          silenciosamente mal calibrado (ADR-0029).
    --profile PRESET      Preset do HardwareProfile. É a ÚNICA fonte de
                          configuração física: protocolo, ordem de canais,
                          pixels/universo, MTU e heartbeat. Sem ele o daemon
                          teria de adivinhar o hardware — e adivinhar a ordem
                          de canais acende a cor errada na fita.
                          Use --list-profiles para ver os disponíveis.
    --list-profiles       Lista os presets e sai.
    --socket CAMINHO      Abre o socket de controlo (UDS, owner-only 0600).
                          Com --socket, o <SHOW.lumyx> é OPCIONAL: o show pode
                          chegar por `load` do ledctl.
    --no-autoplay         Carrega mas não arma nem toca
    --keep-running        Não encerra ao chegar ao fim do show
    -h, --help            Esta ajuda

ENCERRAMENTO:
    Escreva `shutdown` no stdin, ou use --max-ticks.
    NÃO há tratamento de SIGINT/SIGTERM: exigiria uma dependência de sinais, e o
    `shutdown` por IPC é entrega do GS3. Ctrl-C termina o processo, mas de forma
    ABRUPTA — sem a linha final de estado nem o flush do journal.

PRÉ-VOO:
    COM --output o pré-voo é REAL: WifiBlockGuard (ADR-0005, WiFi proibido ao
    vivo) e descoberta ArtPoll dos controladores. Sonda de rede FALHADA numa
    plataforma suportada BLOQUEIA (TD-029; --assume-no-wifi afirma o contrário,
    por execução); só numa plataforma NÃO suportada prossegue COM AVISO — e o
    journal nunca diz `verificado` quando não verificou.

HEARTBEAT:
    Pause/Stop/Finished NÃO apagam o palco: o último frame válido é reenviado
    a cada 800 ms. Nenhum caminho deste processo envia zeros.
";

#[cfg(unix)]
#[derive(Debug)]
struct Args {
    show: Option<String>,
    socket: Option<String>,
    cfg: Config,
    log: Option<String>,
}

#[cfg(unix)]
fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut show: Option<String> = None;
    let mut socket: Option<String> = None;
    let mut cfg = Config { integrity: Integrity::NotVerified, ..Config::default() };
    let mut log = None;

    let mut i = 0;
    while i < argv.len() {
        let a = argv[i].as_str();
        let mut valor = |nome: &str| -> Result<String, String> {
            i += 1;
            argv.get(i).cloned().ok_or_else(|| format!("{nome} exige um valor"))
        };
        match a {
            "-h" | "--help" => return Err(String::new()),
            "--list-profiles" => {
                let reg = led_hardware_profile::HardwareRegistry::with_builtin();
                let mut nomes: Vec<&str> = reg.names().collect();
                nomes.sort_unstable();
                for n in nomes {
                    let p = reg.profile(n).expect("acabou de ser listado");
                    println!(
                        "{n}\n    {} {} · {:?} · {:?} · {} px/universo · MTU {} · hb {} ms",
                        p.identity.vendor,
                        p.identity.model,
                        p.capabilities.protocol,
                        p.capabilities.color,
                        p.limits.pixels_per_universe,
                        p.transport.mtu_bytes,
                        p.transport.heartbeat_ms
                    );
                }
                std::process::exit(0);
            }
            "--tick-ms" => {
                cfg.tick_ms = valor("--tick-ms")?.parse().map_err(|_| "--tick-ms inválido")?
            }
            "--max-ticks" => {
                cfg.max_ticks =
                    Some(valor("--max-ticks")?.parse().map_err(|_| "--max-ticks inválido")?)
            }
            "--log" => log = Some(valor("--log")?),
            "--output" => cfg.output.push(valor("--output")?),
            "--profile" => cfg.profile = Some(valor("--profile")?),
            "--socket" => socket = Some(valor("--socket")?),
            "--assume-integrity" => cfg.integrity = Integrity::AssumedByOperator,
            "--assume-no-wifi" => {
                cfg.assume_no_wifi = led_daemon_bin::preflight::AssumeNoWifi::da_linha_de_comando(&[a])
            }
            "--no-autoplay" => cfg.autoplay = false,
            "--keep-running" => cfg.exit_on_finish = false,
            outro if outro.starts_with('-') => return Err(format!("opção desconhecida: {outro}")),
            caminho => {
                if show.is_some() {
                    return Err("apenas um ficheiro de show".into());
                }
                show = Some(caminho.to_string());
            }
        }
        i += 1;
    }

    if !cfg.output.is_empty() && cfg.profile.is_none() {
        return Err("--output exige --profile (o protocolo e a ordem de canais vêm do \
                    HardwareProfile). Use --list-profiles"
            .into());
    }
    if cfg.profile.is_some() && cfg.output.is_empty() {
        return Err("--profile sem --output não configura nada".into());
    }
    if show.is_none() && socket.is_none() {
        return Err("falta o ficheiro <SHOW.lumyx> (ou use --socket para carregar por IPC)".into());
    }
    Ok(Args { show, socket, cfg, log })
}

/// Lê o stdin numa thread própria e sinaliza o encerramento na linha `shutdown`.
///
/// **EOF NÃO encerra**, de propósito: um daemon supervisionado corre frequentemente com o
/// stdin fechado, e fazer o EOF encerrar mataria o processo à nascença quando o stdin fosse
/// `/dev/null`.
#[cfg(unix)]
fn spawn_stdin_shutdown(flag: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        use std::io::BufRead;
        let stdin = std::io::stdin();
        for linha in stdin.lock().lines() {
            match linha {
                Ok(l) if l.trim().eq_ignore_ascii_case("shutdown") => {
                    flag.store(true, Ordering::Relaxed);
                    return;
                }
                Ok(_) => {}
                Err(_) => return,
            }
        }
        // EOF: a thread termina; o daemon continua.
    });
}

#[cfg(unix)]
fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse_args(&argv) {
        Ok(a) => a,
        Err(msg) => {
            if msg.is_empty() {
                print!("{USAGE}");
                std::process::exit(0);
            }
            eprintln!("erro: {msg}\n\n{USAGE}");
            std::process::exit(2);
        }
    };

    let desc = match &args.show {
        Some(p) => match descriptor_from_path(p, ShowId(1)) {
            Ok(d) => Some((p.clone(), d)),
            Err(e) => {
                eprintln!("erro ao carregar {p}: {e}");
                std::process::exit(1);
            }
        },
        None => None,
    };

    let stdout = std::io::stdout();
    let mut journal = Journal::new(stdout.lock());
    if let Some(path) = &args.log {
        match Journal::new(std::io::stdout()).with_file(path) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("erro: não consigo abrir o log {path}: {e}");
                std::process::exit(1);
            }
        }
        // Reabre já com o ficheiro ligado (a verificação acima falha cedo com erro claro).
        journal = Journal::new(stdout.lock()).with_file(path).expect("verificado acima");
    }

    if args.cfg.assume_no_wifi.is_some() {
        // Aviso VISÍVEL no arranque (D2). O registo no journal é por pré-voo, no `preflight`.
        eprintln!(
            "AVISO: --assume-no-wifi — o operador AFIRMA que não há WiFi ativo. Só tem efeito se \
             a sonda de rede FALHAR; nunca desbloqueia WiFi ativo. Cada uso fica no journal."
        );
    }

    let flag = Arc::new(AtomicBool::new(false));
    spawn_stdin_shutdown(Arc::clone(&flag));

    let mut rt = ShowRuntime::new();
    let mut pacer = SystemPacer::new();

    let outcome = match &args.socket {
        Some(path) => {
            let cp = led_daemon_bin::ControlPlane::new(Arc::clone(&flag));
            let srv = match led_daemon_bin::Server::bind(path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("erro: não consigo abrir o socket {path}: {e}");
                    std::process::exit(1);
                }
            };
            srv.spawn(Arc::clone(&cp));
            led_daemon_bin::run::run_with_control(
                &mut rt, desc, &args.cfg, &mut pacer, &mut journal, &flag, &cp,
            )
        }
        None => {
            let (path, d) = desc.expect("sem --socket o show é obrigatório (verificado no parse)");
            run(
            &mut rt,
            &path,
            d,
            &args.cfg,
            &mut pacer,
            &mut journal,
            &flag,
        )
        }
    };

    std::process::exit(match outcome.reason {
        ExitReason::NeverStarted => 1,
        _ => 0,
    });
}

/// Fora de unix o daemon recusa arrancar (TD-021): o canal de controlo é UDS (ADR-0014) e
/// `ControlPlane`/`Server`/`run_with_control` só existem em unix. Mesmo molde do
/// `led-console` — o binário existe e recusa, em vez de não compilar — e o mesmo exit code
/// da recusa dele (2, `led-console-bin/src/main.rs`).
#[cfg(not(unix))]
fn main() {
    eprintln!("led-daemon: requer unix (canal de controlo UDS, ADR-0014).");
    std::process::exit(2);
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Result<Args, String> {
        parse_args(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn parse_minimo() {
        let a = args(&["show.lumyx"]).unwrap();
        assert_eq!(a.show.as_deref(), Some("show.lumyx"));
        assert_eq!(a.cfg.tick_ms, 20);
        assert_eq!(a.cfg.integrity, Integrity::NotVerified, "integridade NÃO é o padrão");
        assert!(a.cfg.output.is_empty(), "sem --output o daemon continua sem saída");
        assert!(a.cfg.assume_no_wifi.is_none(), "TD-029: o override NUNCA é por omissão");
    }

    /// TD-029 (D2): a flag existe, é só da CLI, e liga o campo — nada mais o liga.
    #[test]
    fn assume_no_wifi_so_pela_flag_explicita() {
        let a = args(&["s.lumyx", "--assume-no-wifi"]).unwrap();
        assert!(a.cfg.assume_no_wifi.is_some());
        assert!(led_daemon_bin::run::Config::default().assume_no_wifi.is_none(), "nunca por omissão");
        // Nenhuma outra flag o liga (falsificador ronda 2, MH1: `--assume-integrity` ligava-o).
        let todas = [
            "--assume-integrity", "--no-autoplay", "--keep-running", "--tick-ms", "20", "--max-ticks", "1",
            "--log", "/tmp/x.jsonl", "--output", "127.0.0.1", "--profile", "esp32-poe-wled-ddp",
            "--socket", "/tmp/x.sock",
        ];
        let mut v = vec!["s.lumyx"];
        v.extend_from_slice(&todas);
        let a = args(&v).unwrap();
        assert!(a.cfg.assume_no_wifi.is_none(), "só --assume-no-wifi liga o override");
        // Nem a AUSÊNCIA de show (o modo do ledctl: só --socket) o liga (MF8).
        for v in [vec!["--socket", "/tmp/x.sock"], vec!["--socket", "/tmp/x.sock", "--output", "127.0.0.1", "--profile", "esp32-poe-wled-ddp"]] {
            let a = args(&v).unwrap();
            assert!(a.show.is_none(), "premissa: sem show");
            assert!(a.cfg.assume_no_wifi.is_none(), "sem show e sem a flag não há override: {v:?}");
        }
        // E o operador consegue descobri-la (MH4): o --help documenta-a.
        assert!(USAGE.contains("--assume-no-wifi"), "a flag tem de estar no --help");
    }

    #[test]
    fn parse_opcoes() {
        let a = args(&[
            "s.lumyx",
            "--tick-ms",
            "40",
            "--max-ticks",
            "10",
            "--log",
            "/tmp/j.jsonl",
            "--output",
            "192.168.2.156",
            "--profile",
            "esp32-poe-wled-ddp",
            "--assume-integrity",
            "--no-autoplay",
            "--keep-running",
        ])
        .unwrap();
        assert_eq!(a.cfg.tick_ms, 40);
        assert_eq!(a.cfg.max_ticks, Some(10));
        assert_eq!(a.log.as_deref(), Some("/tmp/j.jsonl"));
        assert_eq!(a.cfg.output, vec!["192.168.2.156".to_string()]);
        assert_eq!(a.cfg.profile.as_deref(), Some("esp32-poe-wled-ddp"));
        assert_eq!(a.cfg.integrity, Integrity::AssumedByOperator);
        assert!(!a.cfg.autoplay);
        assert!(!a.cfg.exit_on_finish);
    }

    #[test]
    fn erros_de_cli_sao_explicitos() {
        assert!(args(&[]).is_err(), "sem ficheiro nem socket tem de falhar");
        assert!(args(&["--socket", "/tmp/s.sock"]).is_ok(), "com socket o show é opcional");
        assert!(args(&["a.lumyx", "b.lumyx"]).is_err(), "dois ficheiros");
        assert!(args(&["a.lumyx", "--tick-ms"]).is_err(), "opção sem valor");
        assert!(args(&["a.lumyx", "--tick-ms", "abc"]).is_err(), "valor não numérico");
        assert!(args(&["a.lumyx", "--nao-existe"]).is_err(), "opção desconhecida");
        assert!(
            args(&["a.lumyx", "--output", "10.0.0.1"]).is_err(),
            "--output sem --profile tem de falhar: o daemon nao pode adivinhar o hardware"
        );
        assert!(
            args(&["a.lumyx", "--output", "10.0.0.1", "--profile", "esp32-poe-wled-ddp"]).is_ok()
        );
    }

    #[test]
    fn ajuda_e_sinalizada_por_erro_vazio() {
        assert_eq!(args(&["--help"]).unwrap_err(), "");
        assert_eq!(args(&["-h"]).unwrap_err(), "");
    }

    /// **X6 (TD-029 R8.5b): só o argumento EXATO `--assume-no-wifi` liga o override.** Cada variante tem de
    /// ser recusada pelo parser ou ignorada — nunca pode deixar `assume_no_wifi` ligado.
    #[test]
    fn variantes_da_flag_nunca_ligam_o_override() {
        for v in ["--assume-no-wifi=0", "--assume-no-wifi=1", "--assume-no-wifi=true", "--assume-no-wif",
                  "--assume-no-wifi-x", "--assume-no-wifix", "--ASSUME-NO-WIFI", "--Assume-No-Wifi", "-assume-no-wifi",
                  "--assume-no-wifi ", " --assume-no-wifi", "—assume-no-wifi", "--assume_no_wifi", "assume-no-wifi"] {
            match args(&["s.lumyx", v]) {
                Err(_) => {}
                Ok(a) => panic!("variante {v:?} aceite pelo parser (assume_no_wifi={:?})", a.cfg.assume_no_wifi),
            }
        }
        // O argumento exato, sozinho ou repetido, liga-o — e só ele.
        assert!(args(&["s.lumyx", "--assume-no-wifi"]).unwrap().cfg.assume_no_wifi.is_some());
        assert!(args(&["s.lumyx", "--assume-no-wifi", "--assume-no-wifi"]).unwrap().cfg.assume_no_wifi.is_some());
        // Como VALOR de outra opção não é a flag.
        let a = args(&["s.lumyx", "--log", "--assume-no-wifi"]).unwrap();
        assert!(a.cfg.assume_no_wifi.is_none(), "valor de --log não é a flag");
    }

}
