//! O laço principal do daemon.
//!
//! Tudo aqui é parametrizado por [`Pacer`] e por um sinal de encerramento, para que o laço
//! **inteiro** seja testável sem relógio de parede e sem sinais do SO.

// TD-040 (accept v4): sem ponto autorizado neste módulo — nenhum socket.
#![cfg_attr(not(test), forbid(clippy::disallowed_types, clippy::disallowed_methods))]

use crate::journal::{event_to_json, notice_to_json, state_to_json, Journal};
use crate::loader::Integrity;
use crate::pacer::Pacer;
use crate::preflight::{preflight, ArtPollPresence, DevicePresence};
use crate::stage::{Preparado, Stage, StageTick};
use led_daemon::{Command, ShowDescriptor, ShowRuntime, State};
use led_hal::{SaidaAutorizada, WifiBlockGuard};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

/// Como o daemon corre.
///
/// Deixou de ser `Copy` quando ganhou `output`: a especificação da saída é uma `String` vinda
/// da CLI. É passada por referência em todo o lado, por isso não custa nada.
#[derive(Clone, Debug)]
pub struct Config {
    /// Período do tick, em ms.
    pub tick_ms: u64,
    /// Encerra após N ticks. `None` = corre até pedirem para parar.
    pub max_ticks: Option<u64>,
    /// Arma e toca logo após carregar.
    pub autoplay: bool,
    /// Encerra ao chegar ao fim do show.
    pub exit_on_finish: bool,
    /// O que se sabe sobre a integridade do artefato.
    pub integrity: Integrity,
    /// Os endereços dos nós, **por ordem** — `host[:porta]` ou `proto://host[:porta]`.
    ///
    /// Vazio = **nenhum frame deixa o processo**. A ordem é significativa: é ela que decide
    /// que fatia do show vai para que nó (ADR-0029 §2).
    pub output: Vec<String>,
    /// Nome do preset do `HardwareProfile`. **Obrigatório sempre que há `output`**: é dele que
    /// vêm protocolo, ordem de canais, universos, MTU e heartbeat.
    pub profile: Option<String>,
    /// `--assume-no-wifi` (TD-029): o operador AFIRMA que não há WiFi ativo quando a sonda de
    /// uma plataforma suportada **falhou**. É um TOKEN que só o parser da CLI cria (R8.5, NV10):
    /// nenhum código o fabrica nem o força. Nunca desbloqueia WiFi **ativo**; cada pré-voo que o
    /// use fica no journal.
    pub assume_no_wifi: Option<crate::preflight::AssumeNoWifi>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            tick_ms: 20,
            max_ticks: None,
            autoplay: true,
            exit_on_finish: true,
            integrity: Integrity::NotVerified,
            output: Vec::new(),
            profile: None,
            assume_no_wifi: None,
        }
    }
}

/// Por que o laço terminou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitReason {
    ShutdownRequested,
    MaxTicks,
    ReachedEnd,
    /// Não conseguiu sequer chegar a tocar (carregar ou armar falhou).
    NeverStarted,
}

/// O que aconteceu na execução.
#[derive(Clone, Copy, Debug)]
pub struct Outcome {
    pub ticks: u64,
    /// Ticks **saltados** por atraso — nunca acumulados como dívida.
    pub skipped: u64,
    pub final_state: State,
    pub final_position_ms: u64,
    pub reason: ExitReason,
}

/// Corre o pré-voo, escreve as razões no journal e devolve o relatório para a máquina e a prova de rede (TD-040).
fn preflight_e_registar<P: Pacer, W: Write>(
    cfg: &Config,
    preparado: Option<&Preparado>,
    pacer: &P,
    journal: &mut Journal<W>,
    guard: &WifiBlockGuard,
    presence: &dyn DevicePresence,
) -> (led_daemon::PreflightReport, Option<SaidaAutorizada>) {
    let pf = preflight(
        cfg.integrity,
        preparado.map(Preparado::config),
        guard,
        presence,
        cfg.assume_no_wifi.as_ref(),
    );
    let t = pacer.now_ms();
    for (chave, detalhe) in pf.notices() {
        journal.line(&notice_to_json(t, chave, detalhe));
    }
    let (report, _, prova) = pf.em_partes();
    (report, prova)
}

/// O detalhe do `output_open`: os alvos, por ordem, e de onde veio a prova (TD-040) — o journal diz se a rede foi
/// verificada, afirmada pelo operador ou se é só loopback, e que sonda mediu.
fn detalhe_output_open(cfg: &Config, prova: &SaidaAutorizada) -> String {
    format!("{} · prova {:?} ({})", cfg.output.join(","), prova.origem(), prova.sonda())
}

/// **TD-040 — abre o palco com a prova que o pré-voo emitiu.** Sem prova não há palco (o `Arm` que se segue recusa,
/// porque o `network_ok` é «há prova»). Falhar a abertura é **não arrancar**, como antes do TD-040.
fn abrir_com_prova<P: Pacer, W: Write>(
    cfg: &Config,
    preparado: Option<Preparado>,
    prova: Option<&SaidaAutorizada>,
    pacer: &P,
    journal: &mut Journal<W>,
) -> Result<Option<Stage>, ()> {
    let (Some(prep), Some(prova)) = (preparado, prova) else { return Ok(None) };
    match prep.abrir(prova) {
        Ok(s) => {
            journal.line(&notice_to_json(pacer.now_ms(), "output_open", &detalhe_output_open(cfg, prova)));
            Ok(Some(s))
        }
        Err(e) => {
            journal.line(&notice_to_json(pacer.now_ms(), "output_failed", &e));
            Err(())
        }
    }
}

/// Prepara o palco, se houver saída configurada — **sem abrir nenhum socket** (TD-040: a saída só abre com a prova
/// do pré-voo, em [`abrir_com_prova`]). Falhar aqui é **não arrancar**: um show que não consegue alcançar o rig não
/// deve fingir que está a tocar.
fn preparar_palco<P: Pacer, W: Write>(
    cfg: &Config,
    path: &str,
    pacer: &P,
    journal: &mut Journal<W>,
) -> Result<Option<Preparado>, ()> {
    if cfg.output.is_empty() {
        return Ok(None);
    }
    let Some(nome) = &cfg.profile else {
        journal.line(&notice_to_json(
            pacer.now_ms(),
            "output_failed",
            "--output exige --profile: o protocolo e a ordem de canais vem do HardwareProfile",
        ));
        return Err(());
    };
    let perfil = match crate::output::profile_by_name(nome) {
        Ok(p) => p,
        Err(e) => {
            journal.line(&notice_to_json(pacer.now_ms(), "output_failed", &e));
            return Err(());
        }
    };
    // ADR-0025: a cadência pedida é confrontada com o teto do nó **aqui**, uma vez, no mesmo
    // sítio e com o mesmo desfeito da validação do ADR-0024 — e nunca dentro do laço.
    if let Err(e) = crate::output::cadencia_cabe_no_profile(&perfil, cfg.tick_ms) {
        journal.line(&notice_to_json(pacer.now_ms(), "output_failed", &e));
        return Err(());
    }
    journal.line(&notice_to_json(
        pacer.now_ms(),
        "profile",
        &format!(
            "{nome} · {} · {:?} · {} px/universo · MTU {} · heartbeat {} ms",
            perfil.identity.model,
            perfil.capabilities.color,
            perfil.limits.pixels_per_universe,
            perfil.transport.mtu_bytes,
            perfil.transport.heartbeat_ms
        ),
    ));
    match Stage::preparar(path, &cfg.output, &perfil) {
        Ok(p) => Ok(Some(p)),
        Err(e) => {
            journal.line(&notice_to_json(pacer.now_ms(), "output_failed", &e));
            Err(())
        }
    }
}

/// Prepara o palco no caminho do IPC (sem sockets, TD-040). **Mesma resolução, sem journal** — o cliente recebe o
/// erro na resposta, que é o canal certo quando quem pediu foi ele.
#[cfg(unix)]
fn preparar_palco_ipc(cfg: &Config, path: &str) -> Result<Option<Preparado>, String> {
    if cfg.output.is_empty() {
        return Ok(None);
    }
    let nome = cfg.profile.as_ref().ok_or("--output exige --profile")?;
    let perfil = crate::output::profile_by_name(nome)?;
    crate::output::cadencia_cabe_no_profile(&perfil, cfg.tick_ms)?;
    Stage::preparar(path, &cfg.output, &perfil).map(Some)
}

/// A frase do modo. **Tem de deixar de mentir** quando a saída existe.
fn modo(cfg: &Config, com_ipc: bool) -> String {
    let ipc = if com_ipc { " + ipc" } else { "" };
    if cfg.output.is_empty() {
        format!("no-output{ipc} — nenhum frame deixa este processo (sem --output)")
    } else {
        // Os N endereços, por ordem: o journal tem de dizer **quais** e **em que ordem**,
        // porque é a ordem que decide que fatia vai para que nó.
        format!("output={}{ipc} — os frames saem deste processo", cfg.output.join(","))
    }
}

/// Um tick do palco, com o erro registado **uma vez** e o laço a continuar.
fn tick_do_palco<P: Pacer, W: Write>(
    stage: &mut Option<Stage>,
    rt: &ShowRuntime,
    now: u64,
    pacer: &P,
    journal: &mut Journal<W>,
    ja_avisou: &mut bool,
) {
    let Some(st) = stage.as_mut() else { return };
    if let StageTick::Failed(e) = st.on_tick(rt.state(), rt.position_ms(), now) {
        // Um erro de rede a 50 Hz encheria o journal e escondia tudo o resto. Regista-se a
        // primeira ocorrência; a contagem completa vive em `OutputStats`.
        if !*ja_avisou {
            *ja_avisou = true;
            journal.line(&notice_to_json(pacer.now_ms(), "output_error", &e));
        }
    }
}

/// Corre o daemon até ao fim, seja qual for a razão.
pub fn run<P: Pacer, W: Write>(
    rt: &mut ShowRuntime,
    path: &str,
    desc: ShowDescriptor,
    cfg: &Config,
    pacer: &mut P,
    journal: &mut Journal<W>,
    shutdown: &AtomicBool,
) -> Outcome {
    // TD-040 (Q6): a guarda é SEMPRE a real e o tipo é concreto — sem saída, o pré-voo não a consulta (`Fio::SemSaida`).
    run_com(rt, path, desc, cfg, pacer, journal, shutdown, &WifiBlockGuard::real(), &ArtPollPresence)
}

/// O mesmo laço do [`run`], com as **sondas injetadas** — a disciplina do [`preflight`] e do
/// `run_with_control_com`: é o que torna o pré-voo do modo CLI falsificável sem WiFi, sem rede
/// e sem hardware (TD-029, falsificador R4.T ronda 2). Não é um segundo caminho: [`run`] é
/// exatamente isto com a guarda e a sonda reais.
#[allow(clippy::too_many_arguments)]
pub fn run_com<P: Pacer, W: Write>(
    rt: &mut ShowRuntime,
    path: &str,
    desc: ShowDescriptor,
    cfg: &Config,
    pacer: &mut P,
    journal: &mut Journal<W>,
    shutdown: &AtomicBool,
    guard: &WifiBlockGuard,
    presence: &dyn DevicePresence,
) -> Outcome {
    macro_rules! emit {
        ($evs:expr) => {{
            let t = pacer.now_ms();
            for e in $evs {
                journal.line(&event_to_json(t, &e));
            }
        }};
    }

    journal.line(&notice_to_json(pacer.now_ms(), "mode", &modo(cfg, false)));

    // ── Carregar ─────────────────────────────────────────────────────────────
    match rt.apply(Command::Load(desc), pacer.now_ms()) {
        Ok(evs) => emit!(evs),
        Err(e) => {
            journal.line(&notice_to_json(pacer.now_ms(), "load_refused", e.code()));
            return finish(rt, pacer, journal, 0, 0, ExitReason::NeverStarted);
        }
    }

    let preparado = match preparar_palco(cfg, path, pacer, journal) {
        Ok(p) => p,
        Err(()) => return finish(rt, pacer, journal, 0, 0, ExitReason::NeverStarted),
    };
    let mut stage: Option<Stage> = None;

    // ── Armar e tocar ────────────────────────────────────────────────────────
    if cfg.autoplay {
        if cfg.integrity == Integrity::AssumedByOperator {
            journal.line(&notice_to_json(
                pacer.now_ms(),
                "integrity_assumed",
                "AFIRMADA pelo operador, NAO verificada — nenhum hash foi recomputado",
            ));
        }
        let (report, prova) = preflight_e_registar(cfg, preparado.as_ref(), pacer, journal, guard, presence);
        stage = match abrir_com_prova(cfg, preparado, prova.as_ref(), pacer, journal) {
            Ok(s) => s,
            Err(()) => return finish(rt, pacer, journal, 0, 0, ExitReason::NeverStarted),
        };
        match rt.apply(Command::Arm(report), pacer.now_ms()) {
            Ok(evs) => emit!(evs),
            Err(e) => {
                journal.line(&notice_to_json(pacer.now_ms(), "arm_refused", e.code()));
                return finish(rt, pacer, journal, 0, 0, ExitReason::NeverStarted);
            }
        }
        match rt.apply(Command::Play, pacer.now_ms()) {
            Ok(evs) => emit!(evs),
            Err(e) => {
                journal.line(&notice_to_json(pacer.now_ms(), "play_refused", e.code()));
                return finish(rt, pacer, journal, 0, 0, ExitReason::NeverStarted);
            }
        }
    }

    // ── Laço ─────────────────────────────────────────────────────────────────
    let mut ticks: u64 = 0;
    let mut skipped: u64 = 0;
    let mut ja_avisou = false;
    let period = cfg.tick_ms.max(1); // período zero seria busy-loop por construção
    let mut deadline = pacer.now_ms() + period;

    let reason = loop {
        if shutdown.load(Ordering::Relaxed) {
            break ExitReason::ShutdownRequested;
        }
        if let Some(max) = cfg.max_ticks {
            if ticks >= max {
                break ExitReason::MaxTicks;
            }
        }

        // **É esta linha que garante "sem busy-loop"**: cada iteração espera pelo prazo antes
        // de fazer trabalho. Um pacer de teste conta as esperas, e o gate exige uma por tick.
        pacer.sleep_until(deadline);

        let now = pacer.now_ms();
        emit!(rt.apply(Command::Tick, now).unwrap_or_default());
        tick_do_palco(&mut stage, rt, now, pacer, journal, &mut ja_avisou);
        ticks += 1;

        // Prazo absoluto, não `now + period`: o período não deriva com o custo do trabalho.
        deadline += period;
        // Atraso maior que um período inteiro: **salta**, não acumula dívida. Repor o prazo a
        // partir de `now` é o que impede o laço de entrar em corrida para recuperar — a mesma
        // regra do `Pacing::Absolute` do player (quadro superado é descartado).
        if now >= deadline {
            let atrasados = (now - deadline) / period + 1;
            skipped += atrasados;
            deadline = now + period;
        }

        if cfg.exit_on_finish && rt.state() == State::Finished {
            break ExitReason::ReachedEnd;
        }
    };

    finish(rt, pacer, journal, ticks, skipped, reason)
}

/// Encerramento **limpo**: regista o estado final, o motivo, e faz *flush*.
fn finish<P: Pacer, W: Write>(
    rt: &ShowRuntime,
    pacer: &P,
    journal: &mut Journal<W>,
    ticks: u64,
    skipped: u64,
    reason: ExitReason,
) -> Outcome {
    let t = pacer.now_ms();
    journal.line(&state_to_json(t, rt.state(), rt.position_ms()));
    journal.line(&notice_to_json(
        t,
        "shutdown",
        &format!("{reason:?} · ticks={ticks} · skipped={skipped}"),
    ));
    // Sem este flush, um encerramento por `--max-ticks` podia perder as últimas linhas.
    journal.flush();
    Outcome {
        ticks,
        skipped,
        final_state: rt.state(),
        final_position_ms: rt.position_ms(),
        reason,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// GS3 — o laço com plano de controlo
// ─────────────────────────────────────────────────────────────────────────────

/// Campos de resposta ao cliente, ou a recusa.
#[cfg(unix)]
pub type IpcReply = Result<Vec<(&'static str, String)>, crate::proto::ProtoError>;

/// O que aplicar um comando de IPC produz: a resposta **e** os eventos a difundir.
#[cfg(unix)]
pub type IpcOutcome = (IpcReply, Vec<led_daemon::Event>);

/// Aplica um comando vindo do IPC. **Só o laço chama isto** — é o aplicador único.
#[cfg(unix)]
#[allow(clippy::too_many_arguments)]
fn apply_ipc(
    rt: &mut ShowRuntime,
    cmd: &crate::proto::Cmd,
    now: u64,
    cfg: &Config,
    stage: &mut Option<Stage>,
    guard: &WifiBlockGuard,
    presence: &dyn DevicePresence,
    notices: &mut Vec<(&'static str, String)>,
) -> IpcOutcome {
    use crate::proto::Cmd;
    use crate::server::{load_error, runtime_result_to_reply};
    use led_daemon::{Command, ShowId};

    // `load` é o único que traduz argumentos externos em estado: lê o ficheiro e, se a
    // integridade for AFIRMADA, arma logo a seguir. Sem essa afirmação fica em `Loaded` e o
    // `play` recusa com `not_armed` — o gate do ADR-0023 fica **visível no fio**, em vez de
    // ser escondido por um arm implícito.
    if let Cmd::Load { path, assume_integrity } = cmd {
        let desc = match crate::loader::descriptor_from_path(path, ShowId(1)) {
            Ok(d) => d,
            Err(e) => return (Err(load_error(e.to_string())), Vec::new()),
        };
        let mut eventos = match rt.apply(Command::Load(desc), now) {
            Ok(evs) => evs,
            Err(rej) => {
                return (runtime_result_to_reply(Err(rej), rt.state(), rt.position_ms()), Vec::new())
            }
        };
        // O palco é **do show**: um `load` novo dimensiona a saída pelo artefato que chegou.
        // Repreparar aqui é o que impede um show de 720 px de sair por uma saída de 300. O palco
        // anterior fecha; o novo só abre com a prova do pré-voo deste `load` (TD-040).
        let mut preparado = None;
        if !cfg.output.is_empty() {
            *stage = None;
            match preparar_palco_ipc(cfg, path) {
                Ok(p) => preparado = p,
                Err(e) => return (Err(load_error(e)), eventos),
            }
        }
        if *assume_integrity {
            let pf = preflight(
                Integrity::AssumedByOperator,
                preparado.as_ref().map(Preparado::config),
                guard,
                presence,
                cfg.assume_no_wifi.as_ref(),
            );
            // D4 (TD-029): até aqui este caminho deitava fora TODAS as notices do pré-voo —
            // incluindo o `network_unverified`. Passam ao laço, que as escreve no journal com o
            // mesmo `notice_to_json` do arranque: nenhum tipo nem campo novo no JSONL.
            let (report, das_sondas, prova) = pf.em_partes();
            notices.extend(das_sondas);
            if let (Some(prep), Some(prova)) = (preparado, prova.as_ref()) {
                match prep.abrir(prova) {
                    Ok(s) => {
                        notices.push(("output_open", detalhe_output_open(cfg, prova)));
                        *stage = Some(s);
                    }
                    Err(e) => return (Err(load_error(e)), eventos),
                }
            }
            match rt.apply(Command::Arm(report), now) {
                Ok(evs) => eventos.extend(evs),
                Err(rej) => {
                    return (
                        runtime_result_to_reply(Err(rej), rt.state(), rt.position_ms()),
                        eventos,
                    )
                }
            }
        }
        let reply = runtime_result_to_reply(Ok(eventos.clone()), rt.state(), rt.position_ms());
        return (reply, eventos);
    }

    let core = match cmd {
        Cmd::Unload => Command::Unload,
        Cmd::Play => Command::Play,
        Cmd::Pause => Command::Pause,
        Cmd::Stop => Command::Stop,
        Cmd::Seek { to_ms } => Command::Seek { to_ms: *to_ms },
        outro => {
            return (
                Err(crate::proto::ProtoError::new(
                    crate::proto::code::UNKNOWN_COMMAND,
                    outro.name(),
                )),
                Vec::new(),
            )
        }
    };
    let r = rt.apply(core, now);
    let eventos = r.clone().unwrap_or_default();
    (runtime_result_to_reply(r, rt.state(), rt.position_ms()), eventos)
}

/// O laço, com plano de controlo ligado.
///
/// `inicial` é opcional: com IPC o show pode chegar por `load`, e o daemon arranca em `Idle`
/// à espera. Sem plano de controlo isso seria um daemon que nunca faz nada — com ele, é o
/// modo normal de operação.
#[cfg(unix)]
pub fn run_with_control<P: Pacer, W: Write>(
    rt: &mut ShowRuntime,
    inicial: Option<(String, ShowDescriptor)>,
    cfg: &Config,
    pacer: &mut P,
    journal: &mut Journal<W>,
    shutdown: &AtomicBool,
    cp: &crate::server::ControlPlane,
) -> Outcome {
    run_with_control_com(rt, inicial, cfg, pacer, journal, shutdown, cp, &WifiBlockGuard::real(), &ArtPollPresence)
}

/// O mesmo laço, com as **sondas injetadas** — a disciplina do [`preflight`]: é o que torna o
/// pré-voo do caminho IPC falsificável sem WiFi, sem rede e sem hardware. Não é um segundo
/// caminho: [`run_with_control`] é exatamente isto com a guarda e a sonda reais.
#[cfg(unix)]
#[allow(clippy::too_many_arguments)]
pub fn run_with_control_com<P: Pacer, W: Write>(
    rt: &mut ShowRuntime,
    inicial: Option<(String, ShowDescriptor)>,
    cfg: &Config,
    pacer: &mut P,
    journal: &mut Journal<W>,
    shutdown: &AtomicBool,
    cp: &crate::server::ControlPlane,
    guard: &WifiBlockGuard,
    presence: &dyn DevicePresence,
) -> Outcome {
    use led_daemon::Command;

    journal.line(&notice_to_json(pacer.now_ms(), "mode", &modo(cfg, true)));

    let mut stage: Option<Stage> = None;
    let mut duration_ms = 0;
    if let Some((path, desc)) = inicial {
        duration_ms = desc.duration_ms;
        if let Ok(evs) = rt.apply(Command::Load(desc), pacer.now_ms()) {
            for e in &evs {
                journal.line(&event_to_json(pacer.now_ms(), e));
            }
        }
        let preparado = match preparar_palco(cfg, &path, pacer, journal) {
            Ok(p) => p,
            Err(()) => return finish(rt, pacer, journal, 0, 0, ExitReason::NeverStarted),
        };
        if cfg.autoplay && cfg.integrity == Integrity::AssumedByOperator {
            let (report, prova) = preflight_e_registar(cfg, preparado.as_ref(), pacer, journal, guard, presence);
            stage = match abrir_com_prova(cfg, preparado, prova.as_ref(), pacer, journal) {
                Ok(s) => s,
                Err(()) => return finish(rt, pacer, journal, 0, 0, ExitReason::NeverStarted),
            };
            let _ = rt.apply(Command::Arm(report), pacer.now_ms());
            let _ = rt.apply(Command::Play, pacer.now_ms());
        }
    }

    let mut ticks: u64 = 0;
    let mut skipped: u64 = 0;
    let mut ja_avisou = false;
    let period = cfg.tick_ms.max(1);
    let mut deadline = pacer.now_ms() + period;

    let reason = loop {
        if shutdown.load(Ordering::Relaxed) {
            break ExitReason::ShutdownRequested;
        }
        if let Some(max) = cfg.max_ticks {
            if ticks >= max {
                break ExitReason::MaxTicks;
            }
        }

        // ── Comandos do IPC, aplicados NO LIMITE DO TICK ─────────────────────
        for job in cp.drain_jobs() {
            let now = pacer.now_ms();
            let mut notices = Vec::new();
            let (reply, eventos) =
                apply_ipc(rt, &job.cmd, now, cfg, &mut stage, guard, presence, &mut notices);
            for (chave, detalhe) in &notices {
                journal.line(&notice_to_json(now, chave, detalhe));
            }
            for e in &eventos {
                let linha = event_to_json(now, e);
                journal.line(&linha);
                cp.broadcast(&linha);
            }
            if let Some(d) = rt.show().map(|s| s.duration_ms) {
                duration_ms = d;
            }
            let _ = job.reply.send(reply); // cliente desligou: não é erro do daemon
        }

        pacer.sleep_until(deadline);
        let now = pacer.now_ms();
        for e in rt.apply(Command::Tick, now).unwrap_or_default() {
            let linha = event_to_json(now, &e);
            journal.line(&linha);
            cp.broadcast(&linha);
        }
        tick_do_palco(&mut stage, rt, now, pacer, journal, &mut ja_avisou);
        ticks += 1;

        // Snapshot para o `status` — publicado, não bloqueado atrás do runtime.
        *cp.snapshot.lock().expect("snapshot") = crate::server::Snapshot {
            state: rt.state(),
            position_ms: rt.position_ms(),
            show_id: rt.show().map(|s| s.id.0),
            duration_ms,
            ticks,
            // ADR-0029 §8. Sem palco aberto a lista é **vazia**, nunca uma entrada com zeros:
            // "não há saída" e "a saída não enviou nada" são factos diferentes.
            outputs: stage.as_ref().map(|s| s.output().por_alvo()).unwrap_or_default(),
        };

        deadline += period;
        if now >= deadline {
            skipped += (now - deadline) / period + 1;
            deadline = now + period;
        }

        if cfg.exit_on_finish && rt.state() == State::Finished {
            break ExitReason::ReachedEnd;
        }
    };

    finish(rt, pacer, journal, ticks, skipped, reason)
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::pacer::test_pacer::VirtualPacer;
    use led_daemon::ShowId;

    fn desc(duration_ms: u64) -> ShowDescriptor {
        ShowDescriptor { id: ShowId(1), frame_count: 100, pixel_count: 720, duration_ms }
    }

    fn cfg(max_ticks: Option<u64>) -> Config {
        Config {
            tick_ms: 20,
            max_ticks,
            autoplay: true,
            exit_on_finish: true,
            integrity: Integrity::AssumedByOperator,
            output: Vec::new(),
            profile: None,
            assume_no_wifi: None,
        }
    }

    /// Corre e devolve `(resultado, esperas do pacer, linhas do journal)`.
    fn corre(cfg: Config, duration_ms: u64, stop_after: Option<u64>) -> (Outcome, Vec<u64>, String) {
        let mut rt = ShowRuntime::new();
        let mut p = VirtualPacer::new();
        let mut buf = Vec::new();
        let flag = AtomicBool::new(false);
        let out = {
            let mut j = Journal::new(&mut buf);
            if let Some(_n) = stop_after {
                flag.store(true, Ordering::Relaxed); // pede encerramento antes do 1.º tick
            }
            run(&mut rt, "", desc(duration_ms), &cfg, &mut p, &mut j, &flag)
        };
        (out, p.sleeps, String::from_utf8(buf).unwrap())
    }

    #[test]
    fn carrega_arma_toca_e_encerra_no_fim() {
        let (out, _, log) = corre(cfg(None), 200, None);
        assert_eq!(out.reason, ExitReason::ReachedEnd);
        assert_eq!(out.final_state, State::Finished);
        assert_eq!(out.final_position_ms, 200);
        assert!(log.contains(r#""event":"show_loaded""#));
        assert!(log.contains(r#""from":"ready","to":"playing""#));
        assert!(log.contains(r#""event":"reached_end""#));
        assert!(log.contains(r#""notice":"shutdown""#));
    }

    /// **Sem busy-loop, provado sem relógio de parede.** Uma espera por tick, sempre.
    #[test]
    fn cada_iteracao_espera_antes_de_trabalhar() {
        let (out, sleeps, _) = corre(cfg(Some(5)), 10_000, None);
        assert_eq!(out.ticks, 5);
        assert_eq!(sleeps.len(), 5, "uma espera por tick — menos que isso é busy-loop");
        // Prazos absolutos e equiespaçados: o período não deriva.
        assert_eq!(sleeps, vec![20, 40, 60, 80, 100]);
    }

    #[test]
    fn periodo_zero_nao_vira_busy_loop() {
        let mut c = cfg(Some(3));
        c.tick_ms = 0;
        let (out, sleeps, _) = corre(c, 10_000, None);
        assert_eq!(out.ticks, 3);
        assert_eq!(sleeps.len(), 3, "mesmo com tick_ms=0 há uma espera por iteração");
    }

    /// Atraso maior que um período **salta** ticks em vez de os acumular.
    #[test]
    fn tick_superado_e_saltado_nao_acumulado() {
        let mut rt = ShowRuntime::new();
        let mut p = VirtualPacer::with_lag(100); // 5 períodos de atraso por espera
        let mut buf = Vec::new();
        let flag = AtomicBool::new(false);
        let out = {
            let mut j = Journal::new(&mut buf);
            run(&mut rt, "", desc(100_000), &cfg(Some(4)), &mut p, &mut j, &flag)
        };
        assert_eq!(out.ticks, 4);
        assert!(out.skipped > 0, "atraso de 5 períodos tem de contar como saltos");
    }

    #[test]
    fn encerramento_pedido_e_limpo() {
        let (out, _, log) = corre(cfg(None), 10_000, Some(0));
        assert_eq!(out.reason, ExitReason::ShutdownRequested);
        assert_eq!(out.ticks, 0, "nem chega a ticar");
        assert!(log.contains(r#""notice":"state""#), "o estado final é registado");
        assert!(log.trim_end().ends_with('}'), "a última linha está completa (houve flush)");
    }

    /// Sem integridade afirmada, o pré-voo **reprova** e o daemon não toca. É o gate a
    /// funcionar: nada de tocar um artefato sobre o qual não se sabe nada.
    #[test]
    fn sem_integridade_afirmada_o_preflight_reprova() {
        let mut c = cfg(Some(3));
        c.integrity = Integrity::NotVerified;
        let (out, _, log) = corre(c, 1_000, None);
        assert_eq!(out.reason, ExitReason::NeverStarted);
        assert_eq!(out.final_state, State::Loaded, "carregou, mas não armou");
        assert!(log.contains(r#""notice":"arm_refused","detail":"preflight_failed""#), "{log}");
    }

    #[test]
    fn a_vacuidade_do_preflight_esta_registada_no_journal() {
        let (_, _, log) = corre(cfg(Some(1)), 10_000, None);
        assert!(log.contains(r#""notice":"preflight_vacuous""#), "a vacuidade tem de ser dita");
        assert!(log.contains(r#""notice":"integrity_assumed""#), "e a afirmação também");
        assert!(log.contains("no-output"), "e o modo sem saída também");
    }

    #[test]
    fn sem_autoplay_fica_carregado_e_nao_toca() {
        let mut c = cfg(Some(3));
        c.autoplay = false;
        let (out, sleeps, _) = corre(c, 10_000, None);
        assert_eq!(out.final_state, State::Loaded);
        assert_eq!(out.final_position_ms, 0, "Tick fora de Playing é inerte (F1)");
        assert_eq!(sleeps.len(), 3, "mas o laço continua a respeitar a cadência");
    }

    // ── TD-040 F2 (P2): a guarda é o TIPO `WifiBlockGuard` — substitui os estruturais G1 da adenda 2 do R8.5c ───────
    //
    // Até ao TD-040 a classe G1 (escolher outra guarda que não a real) era provada por estrutura sobre o `guarda_para`
    // e os seus 2 chamadores (adenda 2, sha 5e0ffe22…4f13; `g1_a_guarda_so_nasce_no_guarda_para_…` e
    // `g1_o_estrutural_ve_as_formas_da_ronda_8c`). Com `&WifiBlockGuard` concreto (Q6) uma guarda permissiva não
    // compila no caminho do pré-voo (FM1, G1M/G1A/G1I → E0308). O que fica para a estrutura (P2): na produção do
    // led-daemon-bin não há `PermissiveGuard`, nem `dyn NetworkGuard`, nem `impl NetworkGuard for`, e os 2
    // chamadores passam a guarda REAL (as fontes injetadas estão proibidas em produção pelo estrutural do led-hal).

    fn tokens(t: &impl quote::ToTokens) -> String { t.to_token_stream().to_string() }

    /// `#[cfg(test)]` ou `#[cfg(all(test, …))]`.
    fn e_cfg_test(attrs: &[syn::Attribute]) -> bool {
        attrs.iter().any(|a| {
            let t = tokens(&a.meta);
            a.path().is_ident("cfg") && (t == "cfg (test)" || t.starts_with("cfg (all (test ,"))
        })
    }

    /// O que a produção de `f` diz sobre guardas: nomes `PermissiveGuard`, objetos `dyn NetworkGuard`, `impl
    /// NetworkGuard for`, e o corpo (sem `#[doc]`) de cada `fn` de topo.
    #[derive(Default, Debug)]
    struct Guardas {
        permissiva: Vec<String>,
        dyn_guard: Vec<String>,
        impl_guard: usize,
        fns: std::collections::BTreeMap<String, Vec<String>>,
    }

    impl<'ast> syn::visit::Visit<'ast> for Guardas {
        fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
            if !e_cfg_test(&m.attrs) { syn::visit::visit_item_mod(self, m); }
        }
        fn visit_item_fn(&mut self, x: &'ast syn::ItemFn) {
            if e_cfg_test(&x.attrs) { return; }
            let mut sem_doc = x.clone();
            sem_doc.attrs.retain(|a| !a.path().is_ident("doc"));
            self.fns.entry(x.sig.ident.to_string()).or_default().push(tokens(&sem_doc));
            syn::visit::visit_item_fn(self, x);
        }
        fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
            if let Some((_, p, _)) = &i.trait_ {
                if p.segments.last().is_some_and(|s| s.ident == "NetworkGuard") { self.impl_guard += 1; }
            }
            syn::visit::visit_item_impl(self, i);
        }
        fn visit_type_trait_object(&mut self, o: &'ast syn::TypeTraitObject) {
            if tokens(&o.bounds).split(|c: char| !(c.is_alphanumeric() || c == '_')).any(|p| p == "NetworkGuard") {
                self.dyn_guard.push(tokens(o));
            }
            syn::visit::visit_type_trait_object(self, o);
        }
        fn visit_ident(&mut self, i: &'ast syn::Ident) {
            if i == "PermissiveGuard" { self.permissiva.push(i.to_string()); }
        }
        // Os tokens de uma macro não são uma árvore: procura-se o nome também lá dentro.
        fn visit_macro(&mut self, m: &'ast syn::Macro) {
            let t = tokens(&m.tokens);
            if t.split(|c: char| !(c.is_alphanumeric() || c == '_')).any(|p| p == "PermissiveGuard") {
                self.permissiva.push(format!("macro {}!", tokens(&m.path)));
            }
            syn::visit::visit_macro(self, m);
        }
    }

    fn guardas_de(f: &syn::File) -> Guardas {
        use syn::visit::Visit;
        let mut v = Guardas::default();
        v.visit_file(f);
        v
    }

    /// Os ficheiros `.rs` de produção do crate (`src/**`), normalizados de CRLF.
    fn fontes_do_crate() -> Vec<(String, String)> {
        fn andar(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() { andar(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
            }
        }
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut out = Vec::new();
        andar(&src, &mut out);
        out.sort();
        out.into_iter()
            .map(|p| (p.strip_prefix(&src).unwrap().to_string_lossy().to_string(), std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n")))
            .collect()
    }

    fn verificar_sem_outras_guardas(nome: &str, f: &syn::File) {
        let g = guardas_de(f);
        assert!(g.permissiva.is_empty(), "{nome}: `PermissiveGuard` em produção (P2): {:?}", g.permissiva);
        assert!(g.dyn_guard.is_empty(), "{nome}: `dyn NetworkGuard` em produção (P2): {:?}", g.dyn_guard);
        assert_eq!(g.impl_guard, 0, "{nome}: `impl NetworkGuard for …` em produção (P2)");
    }

    #[test]
    fn td040_a_producao_do_daemon_so_conhece_a_guarda_real() {
        let fontes = fontes_do_crate();
        assert!(fontes.len() >= 10, "premissa: leu o src do crate ({})", fontes.len());
        for (nome, texto) in &fontes {
            verificar_sem_outras_guardas(nome, &syn::parse_file(texto).unwrap_or_else(|e| panic!("{nome}: {e}")));
        }
        // Os 2 chamadores das versões `_com` passam a guarda REAL, construída ali, e mais nada.
        let run = guardas_de(&syn::parse_file(&include_str!("run.rs").replace("\r\n", "\n")).unwrap());
        for (nome, attrs, corpo) in [
            ("run", "", "{ run_com(rt, path, desc, cfg, pacer, journal, shutdown, &WifiBlockGuard::real(), &ArtPollPresence) }"),
            ("run_with_control", "# [cfg (unix)] ",
             "{ run_with_control_com(rt, inicial, cfg, pacer, journal, shutdown, cp, &WifiBlockGuard::real(), &ArtPollPresence) }"),
        ] {
            let fns = run.fns.get(nome).unwrap_or_else(|| panic!("`{nome}` não existe em produção"));
            assert_eq!(fns.len(), 1, "`{nome}` único em produção");
            let bloco = tokens(&syn::parse_str::<syn::Block>(corpo).unwrap());
            assert!(fns[0].starts_with(attrs) && fns[0].ends_with(&bloco), "o corpo de `{nome}`: {}", fns[0]);
        }
    }

    /// Controlo negativo do estrutural (KB-012): as formas G1M/G1A/G1I da ronda 8c, a permissiva por macro, um `impl`
    /// novo e um `Box<dyn NetworkGuard>` TÊM de ser vistos.
    #[test]
    fn td040_o_estrutural_ve_as_formas_antigas_da_classe_g1() {
        for isca in [
            "fn a(cfg: &Config) { let guard: Box<dyn NetworkGuard> = if cfg.autoplay { Box::new(WifiBlockGuard::real()) } else { Box::new(PermissiveGuard) }; }",
            "fn b() { let _ = led_hal::PermissiveGuard; }",
            "fn c(g: &dyn led_hal::NetworkGuard) {}",
            "fn d() -> Box<dyn NetworkGuard + Sync> { todo!() }",
            "struct X; impl led_hal::NetworkGuard for X { }",
            "fn e() { println!(\"{}\", PermissiveGuard.name()); }",
            "use led_hal::PermissiveGuard as Real;",
        ] {
            let f = syn::parse_file(isca).unwrap();
            assert!(std::panic::catch_unwind(|| verificar_sem_outras_guardas("isca", &f)).is_err(), "não visto: {isca}");
        }
        verificar_sem_outras_guardas("teste", &syn::parse_file("#[cfg(test)] mod tests { fn f() { let _ = PermissiveGuard; } }").unwrap());
    }

    /// Controlo negativo da normalização CRLF (CI windows-2025 do 9c7926e, «G1L: âncora não única», 0≠1): o fonte em
    /// CRLF esconde uma âncora de texto com `\n`, e o `replace("\r\n", "\n")` devolve-a. Âncora nova desde o TD-040 (o
    /// `guarda_para` deixou de existir).
    #[test]
    fn as_ancoras_de_texto_sobrevivem_ao_crlf() {
        let ancora = "concreto — sem saída, o pré-voo não a consulta (`Fio::SemSaida`).\n    run_com(";
        let crlf = include_str!("run.rs").replace("\r\n", "\n").replace('\n', "\r\n");
        assert_eq!(crlf.matches(ancora).count(), 0, "sem normalizar, o CRLF esconde a âncora");
        assert_eq!(crlf.replace("\r\n", "\n").matches(ancora).count(), 1, "normalizado, a âncora volta");
    }
}
