# CLAUDE.md — LUMYX codebase guide

Reference implementation of the LUMYX LED pixel platform. Architecture is specified in the
`led-strip-platform` skill suite (`~/led-strip-platform-skill/`); this repo builds it
**slice by slice, foundation first**, each slice proving a contract in tested code.

## Definition of Done — read before closing any task

Work closes only when **all gates in [`LUMYX_GOSL.md`](./LUMYX_GOSL.md) pass** — compliance,
perf, protocol, seam — **and this `CLAUDE.md` is updated**. Updating `CLAUDE.md` to match
your change is part of finishing the task, not an afterthought.

LUMYX_GOSL also defines the **Hardware Rules** (WiFi forbidden live; heartbeat never zeros;
2.4 s max gap) and the standard commands **`/seam`** (contract audit), **`/security`**,
**`/phase-gate`**, **`/rollback`** (on an invariant violation, revert the whole file — never
patch inline — and report invariant/file/line), and **`/changelog`** (append a session
entry to [`docs/changelog.md`](./docs/changelog.md) at the end of every session).

## Build & test

```sh
cargo test --workspace                  # all suites (1190 macOS · 1186 Linux · 1078 Windows · 107 binários — medido em 331914e (2026-11-25), CI run 45631768474)
cargo build --workspace --all-targets   # must be warning-free
cargo +nightly miri test -p led-triple   # lock-free unsafe under Miri (5 constructs; led-pixel-engine/src has 0 outside cfg(test))
~/lumyx-e2e.sh                          # full cross-platform E2E validation
~/lumyx-e2e.sh --miri                   # + Miri on the crates hand-listed in the script — today
                                        #   `led-triple audio-core`. NOT auto-derived — today it happens
                                        #   to cover every crate with unsafe in src/ (led-triple 5 +
                                        #   audio-core 3 = 8; led-hal has 0 since its 4 redundant
                                        #   unsafe impls were removed). A new unsafe crate must
                                        #   be added by hand, here and/or in ci.yml.
./scripts/tsc_gate.sh                   # gate de compilacao do contrato TS (ADR-0027)
```

## Crate map (dependency DAG: everything depends on `led-core`, never the reverse)

| Crate | Owns | Sub-skill |
|---|---|---|
| `led-core` | seam types, `ProtocolOutput`/`DeviceDriver`/`IDevice`, `CompiledLayout` | master §3 |
| `led-hal` | `Hal` (sole `ProtocolOutput`), `SimulatorDevice`, `Heartbeat`, `Core` | led-hal |
| `led-layout` | `PixelLogical`/`Layout`, prop generators, `LayoutMapper` | led-layout |
| `led-protocols` | `SacnDevice` (E1.31, unicast + per-universe multicast) + ArtPoll source-conflict detection | led-protocols |
| `led-triple` | **leaf, zero dependencies** — the wait-free `triple` buffer for the render→send handoff (`triple_buffer`/`Producer`/`Consumer`). Holds **all 5 `unsafe`** of this path; the permutation invariant of its 3 slots is the whole safety argument. Extracted so those `unsafe` sit under Miri in isolation — now enforced by the blocking CI job `miri (led-triple)` | led-pixel-engine |
| `led-pixel-engine` | `Effect`s, HSV/gamma, render→send `Pipeline`, audio-reactive bridge, GPU-style compute kernels (`Plasma` + WGSL). **Re-exports `led-triple` as `triple`** (`pub use led_triple as triple`), so `crate::triple::…` still resolves — it no longer owns the buffer, and has **0 `unsafe` in production code**: the only `unsafe` in its `src/` is the test-only counting allocator of the TD-030 O5 (`reactive.rs`, under `#[cfg(all(test, not(loom), not(miri)))]`). `AudioShare` keeps its scalars in the crate's own sequence latch (`seqlock`, no `unsafe`); `arc-swap` left the workspace with TD-030 | led-pixel-engine |
| `led-sequencer` | non-destructive `Timeline`/`Track`/`Clip`/keyframes + `TempoMap` beat-sync; **a `Timeline` is an `Effect`** | led-sequencer |
| `led-audio` | Hann-windowed FFT, band energy, spectral-flux beat detection → `led-core::AudioFeatures` (Phase-1 contract) | led-audio |
| `led-demo` *(bin)* | renders a show to `show.gif` (matrix + sequencer + Plasma + beat-sync); uses the `gif` crate. `show.gif` é **saída gerada, fora do git** (N1, 2026-11-28) | — |
| `audio-core` | **leaf, outside this DAG** — CPAL capture → Hann window → rustfft → its own `AudioFeatures` v1.0 (lumyx-system-architect §3/§11), published via `tokio::sync::watch` | lumyx-system-architect |
| `led-daemon-bin` | **NEW** — o **processo** (GS2): laço, pacer injetável, journal JSONL, loader `.lumyx`. Bin `led-daemon`. **Sem saída** — nenhum frame deixa o processo | — |
| `led-daemon` | **NEW** — a superfície de transporte do engine (ADR-0023): `State` (8 estados), `Command`, `Event`, `ShowRuntime`. **Zero dependências** — nem `led-core`; o pré-voo chega como dado | — |
| `led-console-bin` | **NEW** — a ponte console↔daemon (ADR-0026): **cliente** do IPC v1, processo separado. Traduz transporte e **não** reimplementa domínio — um gate estrutural reprova se máquina de estados, MTU, `refresh_hz`, `Calibration` ou `HardwareProfile` aparecerem aqui. Loopback-only enquanto o ADR-0014 não der auth. **Binário `led-console`** (ADR-0028 D6): `--bind` e `--socket` obrigatórios, sem porta por omissão |
| `console-web` *(fora de `crates/`)* | **NEW** — a Application Shell (ADR-0028 D1). React + TS + Vite, Node 22. Consome `/api/state` e **só** o que ele prova; os tipos vêm do contrato **gerado**, nunca copiados. `src/transport/api.ts` é o único sítio com `fetch`. O proxy do Vite mantém a mesma origem — o console não emite CORS, por decisão |
| `led-bridge` | **integration seam** — the only crate that imports both `audio-core` (v1) and `led-pixel-engine` (v0). Owns: `adapt`/`adapt_into` (v1→v0 adapter), `BridgeHandle` (watch→AudioShare thread), `SimLoop` (hardware-free end-to-end live loop) | — |
| `led-show-recorder` | **NEW** — `.lumyx` binary format: write/read `LogicalFrame` + `AudioSnapshot` streams; `pixel_hash` for regression replay comparison | — |
| `led-readmodel` | read-only snapshot the operator UI polls: `ReadModel` (DeviceStatus + HealthStatus + MetricsView + discovery) + loopback-only serve (ADR-0013/0014) | — |
| `led-hardware-profile` | **NEW** — design-time capability descriptor (ADR-0018): schema, validator, `const` preset table, `HardwareRegistry`, compile → `CompiledLayout` + `DriverConfig`. **+`Transport` (GS4.3): MTU declarado, fragmentação DERIVADA dele.** **+FASE C (ADR-0030): `Capabilities.ports` — uma contagem, não um limite — e `reparticao`, o DONO ÚNICO da aritmética de repartição (§6). `compile_layout` alinha cada porta numa fronteira de universo (§4-bis).** Leaf: depends only on `led-core` | — |

Fluxo de dados (render→saída, áudio→luz, `audio-core` via `led-bridge`): [`docs/architecture/data-flow.md`](./docs/architecture/data-flow.md).

## Invariants that bite (enforced by tests — don't regress)

- **One mapping, applied once, at the HAL.** Nothing above the HAL names a universe/channel.
- **Core holds only `Arc<dyn ProtocolOutput>`** — never a device/socket.
- **Heartbeat resends the last valid frame, never zeros**; max gap to any device **2.4 s**
  (Warning 2.0 s, Critical 2.4 s). **WiFi is forbidden for live shows** (cabled only).
- **No allocation on the hot path** (`led-hal/tests/no_alloc.rs`, counting allocator).
- **Render and send never share a mutable buffer** — the `triple` buffer, which lives in the
  `led-triple` leaf crate (Miri-clean, incl. many-seeds). The permutation invariant of its
  3 slots is the whole safety argument — and breaking it is the negative control: forcing
  producer and consumer onto the same slot makes Miri report a data race.
- **Per-universe wrapping sequence** in sACN; one universe per datagram; per-universe
  multicast group (239.255.hi.lo) — and **one sender per universe** (ArtPoll detects a
  conflict and names the other IP before starting). Multicast needs IGMP on the path (`/security`).
- **Hann window before every FFT** (structural: `magnitude_spectrum` is the only path);
  **`sample_rate` explicit**, never hardcoded; spectral-flux beat with a slow-EMA threshold.
- `audio-core` (separate leaf, see crate map): same Hann/sample_rate/spectral-flux
  invariants, plus its own zero-alloc proof (`audio-core/tests/no_alloc.rs` — `Analyzer`
  hot path + `watch::send`, `AudioFeatures` is `Copy`) and an SPSC ring buffer Miri-clean
  across scheduler seeds (`audio-core/src/ring_buffer.rs`).

## Status (keep current)

17 lib crates + `led-demo` binary + `led-bridge` integration crate + `led-show-recorder` · **1190 tests green no macOS, 1186 no Linux, 1078 no Windows** (0 failed · 9 ignored · 107 binários; a diferença de 4 macOS/Linux são testes macOS-only do `network_guard`; o Windows corre menos porque os testes de UDS/daemon/nó morto são só-unix — TD-021, fechado) — medido em 331914e (2026-11-25, = árvore de 6ce4ade), CI run 45631768474, jobs 139266574799 (macOS), 139266574884 (Linux) e 139266575158 (Windows) · zero warnings.
(20 workspace members; the 17 is that total minus the three named separately.)

CI: **9 checks obrigatórios** na main (lidos pela API em 2026-11-28): `test (ubuntu-24.04)`, `test (macos-26)`,
`test (windows-2025)`, `miri (led-triple)`, `miri (seqlock)`, `loom (TD-030 seqlock)`, `debt gate (audit_gate.py)`,
`gate suite (audit_gate + hook)`, `contrato TS (tsc --noEmit)`. CI da main 6142c02: run 46151555568, 9/9, lido no log.
- `unsafe` em produção: **8** construções (`led-triple` 5, `audio-core` 3), as 8 sob Miri na CI (`miri (led-triple)`:
  7 testes + passo audio-core 5/5). `led-pixel-engine` tem 0 em produção.
- `test (windows-2025)`: bloqueante desde o D11 (ADR-0013 sem emenda: o Windows não orienta a arquitetura); não cobre
  os testes `#[cfg(unix)]`.
- Governance: `scripts/audit_gate.py` (KB-012) — 42 TD · 26 OK · 13 open · 3 wontfix (TD-040 em pending-verification desde 2026-12-04; TD-042 e TD-043 abertos e TD-044 wontfix a 2026-12-05); `test_audit_gate.py` 36/36
  (`N_GATE`), hook 4/4. Regras do gate: docstring de `scripts/audit_gate.py`. A CI **não** corre o e2e.
- O que cada job exige, os canários e o histórico: [ROADMAP I.3](./docs/ROADMAP.md), instantâneo de 2026-11-28.

## Conventions

- Std-only where possible; add a dependency only with a reason. `audio-core` is the first
  crate with real external dependencies (`cpal`, `rustfft`, `tokio` sync) — justified by
  its CPAL/FFT/watch-channel pipeline contract; it remains a leaf so this doesn't ripple
  into the rest of the workspace.
- New seam type or change → edit `led-core` in one place, update both sides + this file.
  (`audio-core`'s `AudioFeatures` is a separate, self-owned contract — see crate map.)
- A new `unsafe` block must come with a test that exercises it (and Miri if concurrent).
- **Não tocar / nunca commitar** (saídas geradas, todas no `.gitignore`): `show.gif`, `*.gif`, `*.lumyx`, `*.sig`,
  `burnin-*.jsonl`, `show_report.json`, `show_drone.json`, `release/`. O `show.gif` esteve trackeado até ao N1
  (2026-11-28, ROADMAP 0.5) e cada `~/lumyx-e2e.sh` regenerava-o — por isso a worktree nunca ficava limpa.
- Ficheiro novo no `led-console-bin` entra nas `FONTES` do `surface_gate`, senão escapa a todos os gates do crate
  (TD-015).
- Controlo negativo por variantes: cada variante no seu target, sha256 do binário distinto (KB-015).
- clippy.toml de segurança: cada entrada com N-cobertura (uma sentinela prova que dispara); entradas inválidas são ignoradas em silêncio (KB-016).
  O lint muda com o `stable`: os canários correm em cada CI (`scripts/gates/td040_clippy_canarios.sh`, job `test`, Linux); `expect` no item que usa o tipo, não num `use std::net::{…}` (no 1.100.1 o lint não dispara aí; o único `expect` num `use` que resta é o `use` simples do sender.rs).

## Regras de trabalho

- Exit code lido **sem pipe**; verde da CI lido **no log**, job a job, nunca no ✔ (KB-013; ROADMAP VI.2).
- Um gate tem de saber reprovar: `N > 0` executados e controlo negativo que o põe vermelho (KB-012).
- Ficheiro em `watched:` que muda ⇒ evidência regenerada **no mesmo commit**, senão o TD fica `stale` (Critical) —
  regra 3 da docstring de `scripts/audit_gate.py`.
- Classes de falha permanentes: [`docs/knowledge-base.md`](./docs/knowledge-base.md) (KB-009…KB-016).

## Session changelog

Entradas em [`docs/changelog.md`](./docs/changelog.md), mais recente primeiro; uma por sessão (`/changelog`):
Done · Invariants verified · Pending · Decisions. Saíram daqui no D2 (2026-11-28), verbatim.

> As **decisões estruturais** (seams, invariantes, escolhas difíceis de reverter)
> estão registradas como ADRs em [`docs/adr/`](./docs/adr/README.md) no formato
> MADR. Uma decisão nova de peso ganha um ADR; correções e features aditivas
> continuam no changelog.
