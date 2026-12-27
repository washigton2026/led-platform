# LUMYX Technical Debt Ledger

Canonical source of truth for all tracked debt items. One entry per TD-ID.
Updates: edit this file + commit. Session ledger (in-chat) must not diverge.

Last updated: 2026-10-07 (schema alinhado com o audit_gate R4.1 — `watched:` e região de prova)

---

## Status legend
- `open`                 — unfixed, work required
- `diagnosed`            — root cause known, not yet fixed
- `closed`               — permanently fixed; requires evidence_ref + negative_control (KB-012)
- `pending-verification` — fix implemented; evidence gate not yet passed (OK dentro do `review_by`; Critical depois)
- `wontfix`              — acknowledged, intentionally deferred

## Closure schema (enforced by scripts/audit_gate.py — KB-012)
Every `closed` TD MUST have:
  evidence_ref:     path to committed artefact proving the fix (test output, grep, etc.)
  negative_control: description of the run that would FAIL if the fix were absent
If it has `source_files:`, the evidence pins EACH of them by content, one line each, at the
start of the line: `watched: <path> sha256:<hex>` (computed when the evidence is generated).
If it has `required_test:`, the evidence declares ONE proof region (`--- prova ---` …
`--- fim da prova ---`) with a structured result line for that test (`test [path::]<name> ... ok`
or `<name>: N passed; 0 failed`, N>0), no FAILED for it, and an `N passed; 0 failed` summary.
The authoritative rules are the docstring of scripts/audit_gate.py.

---

## TD-003 — TEST-SLEEP-001: thread::sleep in integration tests

```yaml
td_id:     TD-003
title:     "8 thread::sleep calls in integration tests make suite timing-sensitive"
severity:  High
status:    closed
closed_on: 2026-06-18 (commit 845e010 — HIGH-3)
fix: |
  All 8 classified as Type A (countable event with spy device available).
  Converted to causal spin-barrier: wait on frames_sent() >= N with 5s deadline
  + 1ms poll. Zero Type B (settling without countable signal) found.

  Conversions:
    lifecycle.rs     sleep(150ms) → wait_for(sim.frames_sent ≥ 3, 5s)
    contract.rs:114  sleep(350ms) → wait_for(sim1.frames_sent ≥ 2, 5s)
    contract.rs:198  sleep(500ms) → wait_for(s1.frames_sent ≥ 4, 5s)
                     (also fixed: _s1 was an unused spy device — now used)
    pipeline_drive   sleep(120ms) → spin sim.frames_sent ≥ 1
    pipeline.rs      sleep(120ms) → spin sim.frames_sent ≥ 1
    audio_bridge.rs  sleep(120ms) → spin sim.frames_sent ≥ 1
    e2e_pipeline.rs  sleep(250ms) → spin sim_dev.frames_sent ≥ 3
    multi_system.rs  sleep(200ms) → spin sim_dev.frames_sent ≥ 2

  Residual sleep(1ms) in each spin-loop body is a poll backoff, not a fixed delay.
  Wall-clock removed from critical path: ~1810ms → <10ms per barrier.

suite:     311 passed, 0 failed. Clippy -D warnings: 0.
evidence_ref:     docs/evidence/td-003-sleeps.txt
negative_control: |
  grep -rn 'thread::sleep' crates/*/tests/ | grep -v 'millis(1)' deve retornar ZERO linhas.
  Qualquer sleep(Nms) com N>1 em /tests/ REPROVA — o artefato de evidência seria não-vazio.
note: |
  DO NOT CONFUSE with TD-009 (KB-009): the 2 wall-clock budget tests
  (mock_analyze_all_realtime_speed, classifier_10k_frames_fast) that regressed
  due to zip() iterator overhead were fixed in LOW-1. Different issue.
```

---

## TD-004 — wgpu→Metal block on startup

```yaml
td_id:     TD-004
title:     "led-pixel-engine GPU path hangs: wgpu request_device blocks on Metal"
severity:  High
status:    closed
closed_on: 2026-06-26
source:    LOW-1 investigation
type:      runtime / startup
root_cause: |
  wgpu::Instance::enumerate_adapters() spawns a Metal command queue on the
  main thread. On macOS 14+ without an active CAMetalLayer, the
  MTLCreateSystemDefaultDevice() call blocks indefinitely waiting for the
  WindowServer connection. Reproduces 100% in headless CI, intermittently
  under load on dev machines. Affected wgpu 0.19.
fix: |
  Option C applied: wgpu already upgraded to 22.1.0 (which includes the
  Metal headless fix from wgpu 0.20+). Confirmed: GpuContext::try_init()
  returns without hanging on macOS headless (no CAMetalLayer needed).

  Additionally implemented the real GPU executor (gpu_executor.rs) that was
  previously only a design doc (references/gpu-compute.md):
  - GpuContext::try_init() — adapter init, returns None gracefully if no GPU
  - GpuPlasmaExecutor — pre-allocated buffers, per-frame dispatch, readback
  - 3 GPU-path tests: init_does_not_hang, parity_with_cpu, deterministic
  - Tests skip gracefully (eprintln + return) when no GPU adapter available

  CPU fallback (ComputeEffect) always present — GPU is additive only.
  Feature gate `gpu` keeps CI green on hardware-less builds.

wgpu_version: "22.1.0"
evidence_ref: docs/evidence/td-004-wgpu-metal-fix.txt
negative_control: |
  `cargo test -p led-pixel-engine --features gpu -- gpu_executor::tests::gpu_executor_init_does_not_hang`
  deve passar (não travar) em qualquer ambiente. Se wgpu voltar ao comportamento de 0.19,
  o teste travaria indefinidamente — um timeout de CI detectaria a regressão.
  O artefato mostra "3 passed; 0 failed" em 0.20s.
```

---

## TD-007 — cargo-audit not running in CI

```yaml
td_id:     TD-007
title:     "cargo-audit was not installed; RUSTSEC advisories unscanned"
severity:  Medium
status:    closed
closed_on: 2026-06-17
fix: |
  cargo-audit 0.22.2 installed via Homebrew bottle (no compile needed).
  audit run: 205 crate dependencies scanned, 0 vulnerabilities.
  1 warning: paste 1.0.15 unmaintained (RUSTSEC-2024-0436) — no CVE,
  severity=warning only. Acceptable: paste is a proc-macro build dep only.
  lumyx-e2e.sh Phase 5 updated to run `cargo audit` on each CI pass.
audit_result:
  vulnerabilities: 0
  warnings:        1
  warning_detail:  "paste 1.0.15 — RUSTSEC-2024-0436 (unmaintained, no CVE)"
evidence_ref:     docs/evidence/td-007-audit.txt
negative_control: |
  cargo audit retornando qualquer linha 'error[' ou 'CRITICAL' REPROVA.
  O artefato mostra '0 vulnerabilities' + 'warning: 1 allowed warning found'.
  Um novo advisory de severidade High/Critical quebraria o gate em lumyx-e2e.sh.
```

---

## TD-008 — AEGS inv#3: flash_buf allocated inside render loop

```yaml
td_id:     TD-008
title:     "Vec allocation inside hot render loop (flash_buf)"
severity:  High
status:    closed
closed_on: 2026-06-17 (commit e858fa8)
fix: |
  Moved flash_buf out of render loop into GPU struct field.
  Eliminates per-frame heap alloc on the hot path.
evidence_ref:     docs/evidence/td-008-flash-buf.txt
negative_control: |
  Reintrodução de 'vec![...]' ou 'Vec::new()' para flash_buf DENTRO do loop de hop
  em led-bridge/src/sim.rs apareceria no grep. O artefato mostra alocação na linha 114
  (antes do loop) e reutilização nas linhas 169-171 (dentro do loop).
```

---

## TD-009 — KB-009/KB-010: cargo fix introduces panics and timing regressions

```yaml
td_id:     TD-009
title:     "cargo fix can introduce slice-panic and timing regressions in audio hot path"
severity:  High
status:    closed
closed_on: 2026-06-17 (commit 73376ed)
subtasks:
  KB-010_panic: |
    capture.rs: cargo fix converted safe empty range loop into slice.fill()
    that panics when start > total (k=7: 216000 > 192000). Guard added.
    Regression test: mock_hop_window_past_buffer_end_no_panic.
  KB-009_timing: |
    fft.rs + beat.rs: zip() iterators added by cargo fix are 3-5x slower
    in debug builds, breaking wall-clock budget tests. Reverted to indexed
    loops with #[allow(clippy::needless_range_loop)] + explanatory comment.
    Tests confirmed: mock_analyze_all_realtime_speed + classifier_10k_frames_fast
    PASSED on stash HEAD → FAILED with zip() → PASSED after revert (KB-009).
    IMPORTANT: both tests PASSED on clean HEAD (not pre-existing). Regressões
    introduzidas pelo fix deste ciclo, não por carga do sistema.
kb_links:  [KB-009, KB-010]
note:      "Permanent rule in docs/knowledge-base.md. Tests are the detectors."
evidence_ref:     docs/evidence/td-009-cargo-fix.txt
negative_control: |
  mock_beat_impulses_detected REPROVA se o panic guard for removido (start>total).
  mock_hop_window_past_buffer_end_no_panic REPROVA se o guard for removido.
  classifier_10k_frames_fast REPROVA se zip() for reintroduzido em fft.rs/beat.rs.
```

---

## TD-002 / TD-010 — RT-LOCK-RENDER-001: lock no render hot-path (AudioShare)

```yaml
td_id:     TD-002
alias:     TD-010 (registrado em 2026-06-18 antes de reconciliação)
title:     "AudioShare scalars() adquiria lock no render hot-path por frame; atomics violavam coerência"
severity:  High
status:    closed
first_closed_on: 2026-06-19 (commit 94c42e4 — ArcSwap)
reopened_on: 2026-10-11
closed_on: 2026-11-26
closed_by: "Decisao do proprietario (2026-11-26): fecha com o TD-030 e com a mesma evidencia (docs/evidence/td-030-fecho-2026-11-26.md). Medicao de fecho N=3000 (PR #65 [MEDICAO], run 45738144174): o seqlock de fix/td-030-seqlock (7aeec49, PR #56) da 0/3000 violacoes em ubuntu-24.04 x86_64, macos-26 arm64 e ubuntu-24.04-arm aarch64. Fecha COM OS MESMOS DESVIOS do TD-030 (ver desvios_fecho): o criterio do accept v3 NAO foi cumprido."
evidence_ref: docs/evidence/td-030-fecho-2026-11-27.md
required_test: audioshare_scalars_beat_timestamp_coherent_under_concurrency
source_files: crates/led-pixel-engine/src/reactive.rs, crates/led-pixel-engine/src/seqlock.rs, crates/led-pixel-engine/tests/td030_estrutural.rs, crates/led-pixel-engine/tests/no_alloc_reativo.rs
fix_substituido: |
  ArcSwap -> seqlock. O fix do primeiro fecho (ArcSwap<AudioScalars>, arc-swap 1.9.1; campos fix_original e
  verified_original abaixo, mantidos como historico) foi substituido pelo latch de sequencia proprio do TD-030
  (crates/led-pixel-engine/src/seqlock.rs, sem unsafe); o arc-swap saiu do workspace. Referencia cruzada: TD-030
  (required_fix_v2/v3, measured, negative_control, desvios_fecho).
reopen_reason: |
  REABERTO (ordem F, 1a): o fecho assentou em «ArcSwap = 0 violações» medido numa execução ISOLADA do teste de
  coerência (evidence_ref abaixo: 1 passed, 45 filtered out). O TD-030 contradiz essa evidência: com outros testes em
  paralelo, o ArcSwap (arc-swap 1.9.1) devolve snapshots de OUTRA instância de AudioShare — macOS x86_64 local 14/3000,
  macos-26 arm64 14/1000; a reprodução mínima só com o arc-swap reproduz (macos-26 arm64 29/1000). A metade
  RT-LOCK-RENDER-001 (sem lock no render) continua verdadeira; a metade «coerente» não. Fecha de novo com o TD-030
  (latch de sequência, src/seqlock.rs), com a evidência dele e por ordem do operador.
history: |
  Commit f6c496c: Mutex → RwLock (melhoria parcial — ainda bloqueante, coerente).
  Commit 60afc4a: RwLock → 7 AtomicU32/U64/Bool — lock-free mas INCOERENTE
    (beat e timestamp_ms podiam vir de publishes diferentes, quebrando BeatFlash).
  Commit 57f7722: volta para RwLock<AudioScalars> — coerente mas lock ainda presente.
  Commit final: ArcSwap<AudioScalars> — lock-free E coerente. Ambas as propriedades.
  (2026-10-11: a coerencia do ArcSwap foi desmentida pelo TD-030; 2026-11-26: substituido pelo seqlock.)
fix_original: |
  HISTORICO (substituido, ver fix_substituido).
  led-pixel-engine/src/reactive.rs + Cargo.toml: dep arc-swap = "1" adicionada.

  AudioShare:
    scalars:  ArcSwap<AudioScalars>  — atomic pointer swap, lock-free load
    spectrum: RwLock<Vec<f32>>       — separado, render() nunca toca

  publish(): self.scalars.store(Arc::new(AudioScalars{..}))
    — um único swap atômico do ponteiro, struct inteira publicada de uma vez.
  scalars(): *self.scalars.load().as_ref()
    — um único load atômico, snapshot coerente de todos os campos.
  with_spectrum(): self.spectrum.read() — fora do hot-path.
reproduce: |
  grep -n 'read()\|write()\|lock()\|borrow()' crates/led-pixel-engine/src/reactive.rs
  → ZERO dentro de scalars(). Só spectrum.write() e spectrum.read() fora do render path.
verified_original: |
  HISTORICO (primeiro fecho, ArcSwap; a evidencia era docs/evidence/td-002-arcswap.txt).
  49 led-pixel-engine tests pass incluindo:
    - audioshare_concurrent_publish_read_no_deadlock (8 threads)
    - audioshare_scalars_beat_timestamp_coherent_under_concurrency (10k frames,
      beat == timestamp_ms%2==1 verificado em cada snapshot, 0 violações)
  Clippy -D warnings: 0. Workspace: 312 passed, 0 failed.
  Miri: gate rodou subset de testes simples (audioshare_after_publish 1 test: ok, 0.43s).
    Teste de 8-threads × 1000 iter sob Miri excede recursos do sistema (OOM/timeout do
    runner). Zero unsafe em reactive.rs — arc-swap encapsula o seu próprio unsafe.
    triple.rs (o único unsafe em led-pixel-engine) permanece Miri-clean (24 seeds, prev).
  KB-011 criado: regra permanente "AudioFeatures cross-thread = snapshot coerente inteiro".
negative_control: |
  O mesmo do TD-030 (evidence_ref, sec. 3): NEG-1 — o ArcSwap pre-correcao (28be05e), intercalado com o seqlock na
  medicao de fecho, da 68/3000 iteracoes com violacao em macos-26 arm64 (run 45738144174, job 139636284296), onde o
  seqlock da 0/3000. NEG-2 — as mutacoes M01, M02, M03, M05, M06, M07, M09 do protocolo do seqlock sao mortas pelo
  loom (run 44972169387, job 137054117026: «7 canarios mortos»).
  Historico (primeiro fecho): com per-field atomics o teste de coerencia dava ~5000 violacoes em 10k frames.
desvios_fecho: |
  Os mesmos do TD-030, aprovados pelo proprietario a 2026-11-26; o criterio do accept v3 NAO foi cumprido.
  (a) Sobreviventes que ficam como divida de forca dos testes: M04 (provavelmente equivalente, a confirmar) e
  S02, S03, S04 — evasões deliberadas ao oráculo estrutural O4; o reforço desse oráculo é decisão pendente.
  (b) DR-6 incompleto: o loom corre na CI mas nao e check obrigatorio da main; o Miri do seqlock nao esta na CI.
  Detalhe no evidence_ref, sec. 4.
```

---

## TD-006 — TEST-BUDGET-001: wall-clock budget em teste é paliativo

```yaml
td_id:     TD-006
title:     "mock_analyze_all_realtime_speed: budget 2.0s alargado era paliativo, não fix"
severity:  Medium
status:    closed
closed_on: 2026-06-19
fix: |
  Opção C implementada: substituir wall-clock assert por hop-count assert.
  O teste mock_analyze_all_realtime_speed agora verifica:
    - results.len() >= n_samples/HOP_SIZE - 4  (todos os hops processados)
    - f.sample_rate == sr em cada resultado     (sample_rate propagado)
  Sem Instant::now(). Determinístico independente de carga do sistema.

  O assert de timing (wall-clock < 5.0s) foi movido para mock_realtime_timing_manual
  com #[ignore], rodado apenas manualmente:
    cargo test -- mock_realtime_timing_manual --ignored
  Esse teste NÃO entra em CI — é para verificação manual de regressão catastrófica.

  cargo audit: arc-swap não introduziu novos advisories. 206 deps, 0 vulns,
  1 warning (paste 1.0.15, mesmo de antes).
  Cenário A confirmado: 10/10 runs = 187 hops exatos (assert_eq, não >=).
evidence_ref:     docs/evidence/td-006-hop-count-10runs.txt
negative_control: |
  assert_eq!(results.len(), 187) reprova se len == 186 (um hop perdido).
  O assert anterior (>= 183) não reprovaria com 184 hops — era não-falsificável (KB-012).
reproduce: |
  Antes: cargo test --workspace → flap ocasional em mock_analyze_all_realtime_speed
  Depois: nunca flapa — sem wall-clock no caminho de CI. assert_eq é falsificável.
```

---

## TD-003b — cluster.rs:320: 9º sleep fixo não contabilizado

```yaml
td_id:     TD-003b
title:     "cluster.rs:320 sleep(250ms) em #[cfg(test)] — não contabilizado em TD-003"
severity:  High
status:    closed
closed_on: 2026-06-18
fix: |
  Convertido para causal barrier: wait_for(sim1.frames_sent >= 3 && sim2.frames_sent >= 3,
  5s timeout). Mesmo padrão dos 8 sleeps de TD-003. O sleep estava em
  led-hal/src/cluster.rs dentro de #[cfg(test)] mod — não em crates/*/tests/,
  por isso escapou da busca original do TD-003.
reproduce: "grep -n 'thread::sleep' crates/led-hal/src/cluster.rs"
evidence_ref:     docs/evidence/td-003b-cluster-sleep.txt
negative_control: |
  grep -n 'thread::sleep' crates/led-hal/src/cluster.rs | grep -v 'millis(1)'
  deve retornar ZERO linhas. Qualquer sleep(Nms) com N>1 REPROVA.
```

---

## TD-011 — M1: contenção do `Mutex` de scratch em `Hal::send_frame`

```yaml
td_id:     TD-011
title:     "M1: Mutex<scratch> contention on Hal::send_frame (render + heartbeat)"
severity:  Medium
status:    wontfix
origin:    "Revisão Constitucional HardwareProfile (FASE 1), achado M1 [VALIDAR]"
measured_on: 2026-07-29
context: |
  Hal::send_frame toma scratch: Mutex<Vec<UniverseData>> por frame (led-hal/src/hal.rs:27,109).
  Em produção a thread de render E a thread de heartbeat chamam send_frame no MESMO Hal, logo
  podem contender no mesmo lock. A revisão marcou a magnitude como NAO MEDIDA ([VALIDAR]).
measurement: |
  Bench de medição (sem alterar produção): crates/led-hal/tests/bench_contention.rs
  (#[ignore] — medição, não gate; commit 8b1f217).
  100k iters, 300px, SimulatorDevice, dev macOS:
    render sozinho     : p50 =    20_651 ns   p99 =    69_678 ns
    render + contender : p50 =    23_558 ns   p99 = 1_419_228 ns
    fator de contenção : p50 = x1.14          p99 = x20.37
decision: |
  RESOLVIDO — nenhuma otimização necessária no escopo atual; otimização ADIADA.
  Razão: pior caso 1.42 ms < 5 ms de orçamento de latência cabeado.
  A mediana é praticamente imune (x1.14). A cauda (x20) foi medida com um contender em loop
  apertado — pior caso sintético, NAO a cadência real do heartbeat (~1 Hz vs ~44 Hz do render),
  portanto a contenção real é rara. Custo do pior caso: ~28% do orçamento em jitter de lock.
caveats: |
  Medido em dev macOS (não na appliance Linux cabeada de produção); SimulatorDevice isola os
  locks in-process (sem latência de fio); a cauda inclui jitter do escalonador, não só o lock.
revisit_when: |
  - cluster (SyncedCluster com múltiplos segmentos ativos)
  - multi-nó físico (2+ nós reais)
  - senders concorrentes de alta frequência (contenção deixa de ser rara)
  - **QUALQUER mudança na forma do fan-out — em particular o ADR-0012 (fan-out paralelo)**
  Caminho natural se revisitado: ArcSwap/triple-buffer no scratch (precedente ADR-0002).
adr_0012_link: |
  Ligação com o ADR-0012, com o mecanismo CORRETO (uma revisão externa sugeriu que o
  fan-out paralelo aumentaria a contenção; a verificação em hal.rs:151-175 mostra que
  o mecanismo é outro):

  Hoje o lock do scratch é adquirido UMA vez por send_frame e mantido durante TODO o
  fan-out sequencial — os send_physical acontecem DENTRO do lock. Portanto:

  - fan-out paralelo NAO acrescenta threads disputando o lock (ele paraleliza o lado
    CONSUMIDOR; os produtores continuam sendo render + heartbeat);
  - o que muda e o TEMPO DE POSSE do lock, que hoje domina a medicao. Sends
    concorrentes tendem a ENCURTAR esse tempo, o que REDUZIRIA a contencao.

  Conclusao: a medicao de TD-011 esta amarrada a forma atual do fan-out. Implementar o
  ADR-0012 a torna NAO REPRESENTATIVA — em qualquer direcao — e exige RE-MEDIR antes de
  qualquer conclusao. Nao e "vai piorar"; e "deixa de valer".
note: |
  status=wontfix conforme o Status legend deste arquivo ("acknowledged, intentionally
  deferred"). O audit_gate.py só exige evidence_ref/negative_control para status=closed
  (audit_gate.py:155), portanto este registro não altera o gate.
```

---

## TD-012 — M6: `CompiledLayout::compile` cresce de forma quadrática em escala

```yaml
td_id:     TD-012
title:     "M6: CompiledLayout::compile is superlinear (O(n x universes)) at large pixel counts"
severity:  Low
status:    wontfix
origin:    "Revisao Constitucional HardwareProfile (FASE 1), achado M6 [VALIDAR]"
measured_on: 2026-07-30
context: |
  Em led-core/src/mapping.rs, `compile` faz por atribuicao uma busca linear no vetor de
  devices (`per_device.iter().position`) e outra na lista de universos daquele device
  (`.contains(&a.universe)`). A segunda cresce com o numero de universos; com um device
  unico, universos ~ n/pixels_por_universo, o que da crescimento quadratico em n.
measurement: |
  Bench de medicao (sem alterar producao): crates/led-hal/tests/bench_compile_scale.rs
  (#[ignore]). 1 device, 170 px/universo, dev macOS, build debug:
      1.000 px ->   0,91 ms
      6.200 px ->   5,37 ms   (x6,2 pixels -> x5,9 tempo: ainda ~linear)
     25.000 px ->  46,12 ms   (x4,0 pixels -> x8,6 tempo: superlinear)
     50.000 px -> 142,46 ms   (x2,0 pixels -> x3,1 tempo)
    100.000 px -> 516,61 ms   (x2,0 pixels -> x3,6 tempo; quadratico seria x4)
decision: |
  RESOLVIDO - nenhuma otimizacao necessaria; otimizacao ADIADA.
  O crescimento quadratico esta CONFIRMADO, mas `compile` roda UMA vez no startup e nunca
  no hot path. No rig real (6.200 px) custa 5,4 ms - desprezivel. Mesmo a 100k px sao
  ~0,5 s de startup em debug (release e substancialmente menor).
guard: |
  Guarda falsificavel que roda em toda suite:
  compiling_the_real_rig_stays_well_under_a_second - 6.200 px deve compilar em < 1 s.
  Se um dia falhar, a otimizacao deixou de ser opcional.
revisit_when: |
  - rigs acima de ~50.000 pixels
  - startup passar a ser sensivel a latencia (hot-reload de layout, por exemplo)
  Correcao natural: trocar as buscas lineares por HashMap<(DeviceId,u16), usize> em `compile`.
  Custo: toca led-core (Frozen no CONTRATO, mas a mudanca seria interna ao corpo da funcao,
  sem alterar assinatura) - avaliar com semver-guardian na epoca.
note: |
  status=wontfix conforme o Status legend deste arquivo. O audit_gate.py so exige
  evidence_ref/negative_control para status=closed, portanto este registro nao altera o gate.
```

---

## TD-013 — F2: artefato recortado não é autenticado antes do playback

```yaml
td_id:     TD-013
title:     "Artefato de bake não tem manifesto/assinatura, e play_streaming_unverified emite sem verificar"
severity:  High
status:    open
origin:    "Revisão de segurança da 1a fatia do F2 (ADR-0022 D1/D3), 2026-08-03"
context: |
  Provado por leitura de codigo, nao presumido:
  1. signing.rs:46-56 — canonical_bytes assina
     SIGNING_VERSION | frame_count | pixel_count | aggregate_hash | frame_hashes[..].
     No recorte pixel_count muda, aggregate_hash muda e TODO frame_hashes muda. Logo a
     assinatura do show do rig NAO autentica o artefato derivado — por aritmetica, nao
     por politica.
  2. bake.rs — bake() devolve apenas u32 (contagem de quadros). Nao produz ReplayManifest
     nem sidecar para o artefato. grep por ReplayManifest/sign em bake.rs: so comentario.
  3. led-player/src/stream.rs — play_streaming_unverified le um quadro e envia. grep por
     verify/pinned: so comentario. O binario faz certo
     (main.rs:175 collect_all -> 218 from_records -> 219 compara sidecar -> 226
     verify_manifest_pinned -> 412 play), e faz certo PORQUE tudo esta em RAM.
  4. Estrutural: ReplayManifest::from_records exige &[ShowRecord] — exatamente o que o modo
     fluxo se recusa a materializar.
impact: |
  Um traje poderia tocar bytes nao autenticados. Sem rede durante o numero (ADR-0022 D4/D6)
  nao ha ninguem do outro lado para notar — o mesmo cegamento que motivou a D7.
mitigation_now: |
  A funcao chama-se play_streaming_unverified: o risco viaja para todo call-site e todo grep,
  nao fica escondido em documentacao. Alcance verificado em 2026-08-03: reexport publico em
  led-player/src/lib.rs; ZERO chamadas no binario; ZERO flags CLI; ZERO exemplos; ZERO
  runbooks. Nenhum comando de producao alcanca este caminho.
required_fix: |
  Proxima fatia obrigatoria do F2. Reusar ADR-0004 integralmente — mesmo ReplayManifest,
  mesma ShowSigner, mesmo verify_manifest_pinned, mesmo sidecar. PROIBIDO criar segunda
  assinatura, segundo formato ou politica paralela.
  a) Construtor INCREMENTAL de ReplayManifest, alimentado quadro a quadro.
  b) bake() passa a devolver o ReplayManifest derivado, para o estudio assinar o artefato
     com a MESMA chave e o MESMO formato de sidecar.
  c) Verificacao integral com chave pinada ANTES do 1o quadro: passada 1 constroi o
     manifesto e verifica; so entao passada 2 emite.
required_test: manifesto_incremental_identico_ao_materializado
negative_control: |
  DOIS controles, ambos obrigatorios:
  1. Equivalencia: manifesto incremental deve ser IDENTICO ao de from_records (byte a byte,
     incluindo aggregate_hash e todo frame_hashes). Se divergir, a assinatura nao fecha e o
     gate tem de reprovar — senao ele nao prova equivalencia nenhuma.
  2. Adulteracao re-assinada: artefato recortado com UM pixel alterado, re-assinado com
     chave de atacante, verificado com a chave do estudio fixada => o playback tem de
     recusar ANTES do 1o quadro, provado por frames_played == 0. Analogo direto de
     redteam_resigned_tamper_defeats_unpinned_verify (RT-001).
review_by: "proxima fatia do F2 — bloqueia qualquer uso do modo fluxo em traje ou palco"
```

---

## Closed items — summary table

| TD-ID   | Title (short)                         | Closed     | Commit   |
|---------|---------------------------------------|------------|----------|
| TD-002  | RT-LOCK-RENDER-001 ArcSwap lock-free  | 2026-06-19 | 2f80574  |
| TD-003  | 8 thread::sleep em tests (tests/)     | 2026-06-18 | 845e010  |
| TD-003b | 9º sleep cluster.rs #[cfg(test)]      | 2026-06-18 | f6c496c  |
| TD-005  | adapt() aloca per-call                | closed     | (adapt_into no loop de produção) |
| TD-006  | wall-clock budget → hop-count fix     | 2026-06-19 | pending  |
| TD-007  | cargo-audit not installed             | 2026-06-17 | LOW-1    |
| TD-008  | flash_buf alloc em render loop        | 2026-06-17 | e858fa8  |
| TD-009  | cargo fix → slice panic + zip timing  | 2026-06-17 | 73376ed  |
| TD-010  | (alias de TD-002)                     | 2026-06-19 | 2f80574  |

## Open items — a fonte é o ficheiro, não uma tabela

Havia aqui uma tabela mantida à mão. Foi **apagada em 2026-09-13**, e a razão é medida:
listava `TD-004` como `High/open` quando o ficheiro diz `status: closed`, e continha **2**
entradas quando o ficheiro tinha **7** `status: open` (TD-013, TD-014, TD-017, TD-018,
TD-019, TD-020, TD-021) — errava nos dois sentidos, e só o TD-013 estava certo.

Era uma **vista derivada** de dados que o `scripts/audit_gate.py` já imprime, entrada a
entrada e com o status de cada uma, em **cada commit**. Reconciliá-la seria reiniciar o
relógio até apodrecer outra vez. A regra da casa é *reutilizar, não duplicar* — e uma
segunda fonte de verdade que diverge em silêncio é precisamente o que este ficheiro existe
para registar, não para praticar.

**Para ver o que está aberto:** `python3 scripts/audit_gate.py`, ou
`grep -B4 '^status:    open' docs/technical-debt-ledger.md`.

## Note — tokio async sleeps in led-protocols (NOT part of TD-003)

```yaml
scope:  led-protocols/tests/heartbeat_test.rs, parallel_send.rs
status: 5 of 7 converted to causal barriers (HIGH-3 continuation, 2026-06-18)
        1 kept as-is: heartbeat_silent_before_first_update:69 — TYPE B
        (asserts ABSENCE of events; timing window is the test's intent)
distinction: |
  These are tokio::time::sleep (async cooperative yield), not thread::sleep
  (OS thread block). A different risk profile from TD-003. Converted where
  beneficial; the one Type B is documented and acceptable.
```

## TD-014 — F-01 (resíduo): `console.dropped` é prometido como reportado, e não é

```yaml
td_id:     TD-014
title:     "A perda de eventos por browser lento tem contador, tem ADR que exige reporte, e nenhum caminho ate ao operador"
severity:  Medium
status:    pending-verification
fix_ref:   "branch fix/td-014 (2026-09-27): GET /api/dropped -> {dropped, since}, ADR-0026 §13-bis. Decisoes do operador: canal novo GET (nao SSE, /api/upstream intocado), contador GLOBAL cumulativo, delta no cliente, produtor = console, `since` = arranque do console."
pending_gate: |
  1. O PR de fix/td-014 MERGEADO na main, com a CI lida no log.
  2. O OPERADOR ve o contador no console com uma perda INDUZIDA (um separador que abre
     o SSE e nao le, e uma enchente de eventos): a seccao DROPPED mostra `dropped` a
     crescer e `+N` em "Since last read". Visual = NOT_MEASURED ate la; nenhum teste
     automatico o substitui.
origin:    "Achado separado durante o fecho do F-01 (COMMAND 04), 2026-08-13. NAO incorporado ao F-01 por decisao do responsavel: e uma expansao de observabilidade, e F-01 era correccao de fronteira de verdade."
context: |
  Verificado por grep, nao presumido:

  1. ADR-0026 §13 diz, literalmente: "Fila cheia -> descarta o mais antigo e
     incrementa `console.dropped`, que e REPORTADO, nao escondido."
  2. O comentario de modulo de fanout.rs repete a promessa: "O contador e
     **reportado** (`console.dropped`), nao escondido: o operador tem de saber
     que a sua vista esta incompleta."
  3. `grep -rn "console.dropped" --include=*.rs crates/` devolve UMA ocorrencia:
     o comentario acima. NAO existe identificador, campo, cabecalho nem rota com
     esse nome em lado nenhum.
  4. `Subscriber::descartados()` e `Fanout::descartados_totais()` existem e estao
     correctos. Consumidores: `tests/sse.rs:249`. UM, e e um teste. Zero em
     producao, zero em `ROTAS`, zero no contrato gerado.

  A medicao existe e esta provada (o teste `browser_lento_nao_aplica_backpressure_e_a_perda_e_contada`
  afirma 96 descartes exactos). O que falta e o mesmo elo que faltava no F-01:
  a API.
impact: |
  Um operador com um separador lento ve uma lista de eventos INCOMPLETA e nao tem
  como saber disso. E a forma mais barata do defeito que o ADR-0026 §9 existe para
  impedir: nao ha estado falso no ecra, ha uma AUSENCIA que se parece com silencio.
  Um daemon parado e um browser a perder eventos produzem hoje a mesma tela.

  Severidade Medium e nao High porque exige um browser genuinamente lento — a fila
  e de 256 eventos por browser — e porque nada e AFIRMADO de falso; o que existe e
  omissao. Mas a promessa escrita no ADR nao esta cumprida, e uma promessa por
  cumprir num documento aceite e pior que uma lacuna nao documentada: quem ler o
  §13 conclui que o reporte existe.
mitigation_now: |
  Nenhuma. O contador e correcto e esta testado; simplesmente nao chega a ninguem.
  Nao ha mascara nem valor fabricado — a ausencia e honesta, so nao e visivel.
required_fix: |
  Fatia propria. Duas decisoes por tomar, e nenhuma e edicao:

  a) ONDE. O F-01 acabou de estabelecer o precedente: facto do console vive em
     superficie do console, nunca dentro do envelope do daemon. `/api/upstream`
     e a rota natural para o acompanhar, mas acrescentar-lhe um campo alarga um
     contrato que acabou de ser congelado como "um booleano e mais nada" — o que
     exige emendar o ADR-0026 §9-quinquies, nao so escrever codigo.
  b) O QUE. `descartados_totais()` e cumulativo e agrega TODOS os browsers. O
     operador quer saber se A SUA vista esta incompleta, nao a soma. Por browser
     exigiria identidade de sessao no SSE, que nao existe. Decidir antes de medir.

  PROIBIDO: inventar um `console.dropped` com semantica diferente da que o §13
  descreve; expor o acumulado como se fosse estado actual (o erro que o
  `subscricoes_ipc()` ja tem documentado no fanout.rs); ou renomear o campo para
  algo que soe melhor — o nome esta no ADR e e o contrato.
falsification_required: |
  Um teste que encha a fila de um browser (100x a capacidade, como o
  `browser_lento_...` ja faz) e afirme que o numero de descartes CHEGA ao cliente.
  Controle negativo obrigatorio: um browser que le tudo tem de reportar zero — sem
  isso, um campo que devolvesse sempre uma constante passaria.
  FEITO em fix/td-014: `perda_induzida_faz_dropped_crescer_na_rota` (cresce) e
  `browser_que_le_tudo_reporta_zero` (zero). Mutacao «rota devolve constante 96» ->
  os dois reprovam; revertida -> verdes.
# review_by retirado em 2026-09-27: era texto ("proxima fatia de observabilidade do
# console"), que num pending-verification o audit_gate trata como Critical. Esta e essa
# fatia; nenhum prazo novo foi decidido, e nao se inventa uma data.
```

---

## TD-015 — `surface_gate` lê código de teste como se fosse produção, e `main.rs` fica de fora

```yaml
td_id:     TD-015
title:     "As FONTES do surface_gate excluem main.rs, e o filtro nao distingue #[cfg(test)] de producao"
severity:  Medium
status:    closed
evidence_ref: docs/evidence/td-015-surface-gate-main-rs.txt
required_test: nenhum_blackout_na_superficie_nem_no_codigo
source_files: crates/led-console-bin/tests/surface_gate.rs
negative_control: |
  Tres controlos, e o B e o que impede a "correccao" de ser um desligar do gate:
  A) `blackout` em codigo de PRODUCAO do main.rs -> REPROVA, nomeando o ficheiro.
  B) NEGATIVO: a lista da linha 319, dentro do mod tests, NAO reprova. Sem isto, cortar
     no `mod tests` poderia ter simplesmente apagado o gate em vez de o corrigir.
  C) `grand_master` em producao de surface.rs -> REPROVA. Prova que o corte nao
     desligou a verificacao nos nove ficheiros que ja estavam nas FONTES.
resolucao: |
  `linhas_de_codigo` passa a cortar no `mod tests`, REUSANDO o idioma que o proprio
  `main.rs` ja usava contra si mesmo (`FONTE.split("mod tests")`) — e nao um filtro por
  `#[cfg(test)]`, que nao apanharia o `#[cfg(all(test, unix))]` do main.rs. Com o corte
  no sitio, `main.rs` entrou nas FONTES: a superficie da CLI passa a ser coberta pelos
  tres gates textuais do crate.
origin:    "Encontrado ao verificar o fechamento documental do F-01, 2026-08-13"
context: |
  Provado por leitura e contagem, nao presumido:

  1. `crates/led-console-bin/src/` tem DEZ ficheiros. NOVE estao nas `FONTES` do
     `tests/surface_gate.rs`. O decimo — `main.rs`, a superficie da CLI — nao esta.
     Foi acrescentado no COMMAND 03 sem entrar na lista, apesar de o changelog deste
     repo avisar tres vezes seguidas que "um ficheiro novo que nao entre ali escapa
     a TODOS os gates do crate" (entradas de 2026-08-09c, 09d e 09e).

  2. Tres gates leem as `FONTES` (linhas 71, 105 e 128): as palavras proibidas do
     ADR-0017, a segunda-fonte-de-verdade, e o timeout duplicado. `main.rs` escapa
     aos tres. Um `--blackout` acrescentado a CLI nao seria apanhado por nenhum.

  3. A causa de nao ter sido corrigido antes nao e esquecimento simples: `main.rs`
     NAO PODE ser acrescentado como esta. A linha 319 e

         for proibido in ["blackout", "--auth", "--cors", "0.0.0.0"] {

     dentro do proprio `mod tests` de `main.rs` — um teste que verifica que o
     `--help` nao menciona nada disso. E `linhas_de_codigo` (surface_gate.rs:29-34)
     so filtra comentarios: `//` e `*`. Nao conhece `#[cfg(test)]`. Acrescentar
     `main.rs` faz o gate do ADR-0017 reprovar por causa de um teste que existe
     precisamente para impor a mesma regra.

  4. E o problema e maior que `main.rs`: QUATRO dos nove ja nas FONTES tem `mod tests`
     inline (fanout.rs, limits.rs, surface.rs, truth.rs). O gate le esse codigo de
     teste como producao. Passam por SORTE — nenhum dos seus testes calha conter uma
     palavra proibida. Nao passam por desenho.

     CORRECCAO DE UM ERRO MEU: a primeira versao desta entrada dizia "os NOVE tem
     TODOS mod tests (9/9)". Era falso. O numero veio de um `grep -c ... || echo 0`,
     que imprime DOIS zeros quando nao ha acerto — e `"0\n0" != "0"` da verdadeiro
     para todos. E exactamente o bug de shell que este repo ja registou em 2026-07-11b,
     e cai nele. Recontado sem o `|| echo 0`: sao 4, nao 9.

  5. E `main.rs` ja resolve este problema CONTRA SI PROPRIO. A linha 253-254:

         const FONTE: &str = include_str!("main.rs");
         let producao = FONTE.split("mod tests").next().expect(...);

     O idioma certo ja existe no repo, escrito para o ficheiro que esta de fora. E e
     mais forte que filtrar `#[cfg(test)]`: o `main.rs` usa `#[cfg(all(test, unix))]`,
     que um filtro por `cfg(test)` nao apanharia.
impact: |
  A superficie da CLI — o unico sitio onde um operador escreve flags — nao tem
  nenhum gate estrutural. E a proteccao dos outros nove e mais fraca do que parece:
  depende de nenhum teste futuro nomear uma palavra proibida, que e exactamente o
  que um teste que PROIBE essa palavra tem de fazer.

  E a mesma classe que este repo ja corrigiu uma vez e nao fechou: "um gate nao pode
  ser o sitio onde o proibido e escrito" (F1-B, 2026-08-09). A correccao de entao
  moveu a lista de `surface.rs` para dentro do teste; o gate continuou sem saber
  distinguir teste de producao.
mitigation_now: |
  Nenhuma activa. `main.rs` esta limpo hoje: grep das 16 palavras proibidas devolve
  zero em codigo de producao (o unico acerto e a linha 319, que e o teste). Portanto
  nao ha defeito a correr — ha uma proteccao que nao cobre o que diz cobrir.
required_fix: |
  DECISAO antes de codigo, porque ensinar o gate a parar em `#[cfg(test)]` muda o que
  os NOVE ficheiros passam a ser verificados contra, e pode revelar violacoes hoje
  invisiveis:

  a) Ensinar `linhas_de_codigo` a cortar no `mod tests`, REUSANDO o idioma que o
     `main.rs` ja usa contra si proprio, e so depois acrescentar `main.rs` as FONTES.
     Cortar por `mod tests` e melhor que filtrar `#[cfg(test)]`: apanha tambem o
     `#[cfg(all(test, unix))]` do `main.rs`. Custo: o gate deixa de ver codigo de
     teste — correcto, mas e uma reducao de alcance que tem de ser deliberada.
  b) Acrescentar `main.rs` e mover a lista da linha 319 para outro sitio. Rejeitado
     a partida: a lista esta ja no sitio que o F1-B prescreveu (dentro do teste), e
     move-la outra vez seria repetir o ciclo em vez de o fechar.

  Recomendo (a). Nao implementado: e uma decisao sobre o alcance de um gate.
falsification_required: |
  Depois de (a): plantar `blackout` em codigo de PRODUCAO de `main.rs` e confirmar
  que o gate reprova. Controle negativo obrigatorio: a linha 319 (a lista dentro do
  teste) tem de continuar a NAO reprovar — sem esse segundo controlo, a correccao
  pode ter simplesmente desligado o gate.
review_by: "proxima fatia que toque led-console-bin"
```

---

## TD-016 — O DDP não tem como expressar um offset de pixels, e é o campo de instância do multi-controlador

```yaml
td_id:     TD-016
title:     "DdpOutput fixa pixel_offset em 0 nos tres construtores; o daemon nao tem como enderecar o 2.o no"
severity:  High
status:    closed
fixed_in:  "5561aa0 — `DdpOutput::with_pixel_offset`, aditivo"
evidence_ref: docs/evidence/td-016-ddp-pixel-offset.txt
negative_control: |
  DOIS controlos, porque um so nao chegava:
  A) parametro ignorado (`.pixel_offset = 0`) -> left [0] vs right [2160]: reproduz o
     defeito com a API ja a existir.
  B) offset em PIXELS em vez de BYTES -> left [720] vs right [2160]. Existe porque um
     teste que so afirmasse "o offset chega" passaria com a unidade errada — o valor
     chega na mesma, e o 2.o no escreveria EM CIMA do 1.o em vez de a seguir.
  E dentro do teste, `assert_ne!(no1, no2)`: sem ele, olhar so para um no passaria com
  ambos a zero, que e o defeito.
origin:    "Investigacao do ADR-0029 (saida multi-controlador), 2026-08-14"
context: |
  Provado por leitura de codigo, nao presumido:

  1. led-player/src/lib.rs:172, 186, 204 — os TRES construtores do `DdpOutput` chamam
     `DdpDevice::new(addr, 0)` / `with_format(addr, 0, format)`. O `0` esta escrito a mao.
     Nao e um parametro que o daemon se esqueceu de passar: e um parametro que a API do
     `DdpOutput` NAO EXPOE. Nao ha por onde passar outro valor.

  2. `grep pixel_offset crates/led-daemon-bin/` devolve ZERO. O daemon nunca o menciona,
     nem em producao nem em teste.

  3. O protocolo suporta-o: `DdpDevice.pixel_offset` (ddp.rs:262) e `offset_bytes` viaja no
     cabecalho, big-endian (ddp.rs:104), com testes de unidade a afirma-lo
     (`p2.offset_bytes == 365 * 4`).

  4. ASSIMETRIA MEDIDA. O campo de instancia do Art-Net/sACN — `first_universe` — E honrado
     e E afirmado no fio (`wled_driver.rs:345`, universos consecutivos para 0/1/7/100).
     O equivalente do DDP nao tem nem API nem teste.
impact: |
  E exactamente a classe de defeito que o GS4.3 apanhou no `RgbOrder` e o GS4.4 no MTU:
  um campo que o fio suporta e que ninguem no daemon honra — invisivel enquanto houver um
  so no, porque com um alvo o offset correcto E zero.

  Com N nos deixa de ser invisivel: os cinco WLED do rig receberiam todos o mesmo intervalo
  de pixels a partir do offset 0. O robo 1 acenderia; os robos 2 a 5 acenderiam a MESMA
  coisa que o 1, em vez da sua parte do show. Nao e palco escuro — e pior de diagnosticar,
  porque parece funcionar.
mitigation_now: |
  Nenhuma necessaria hoje: com um unico alvo, offset 0 e o valor correcto, e o caminho DDP
  esta validado em hardware nessa configuracao (94/94 frames, 2026-07-20). O defeito e
  latente, nao activo.
required_fix: |
  Pertence a fatia do ADR-0029 e e PRE-REQUISITO dela, nao consequencia:

  a) `DdpOutput` ganha o offset na API (`with_offset` ou parametro nos construtores),
     propagando-o ao `DdpDevice` que ja o aceita. ZERO logica nova de protocolo.
  b) Um teste discriminante que leia os datagramas de um socket e afirme o `offset_bytes`
     de CADA alvo — o equivalente DDP do que o `wled_driver.rs:345` ja faz para o
     `first_universe`. Sem ele, a correccao nao seria falsificavel.
  c) Controlo negativo obrigatorio: dois alvos com offsets diferentes tem de produzir
     `offset_bytes` DIFERENTES no fio. Um teste que so verificasse "o offset chega" passaria
     com os dois a zero.
review_by: "fatia do ADR-0029 (saida multi-controlador)"
```

## TD-017 — Daemon e player divergem na politica do universo fora da faixa de 15 bits

```yaml
td_id:     TD-017
title:     "O daemon RECUSA um universo fora da faixa; o led-player AVISA e prossegue, e o pacote sai mascarado"
severity:  Medium
status:    open
origin:    "Revisao A1 (porta de saida multi-controlador), 2026-08-17"
context: |
  Provado por leitura de codigo, nao presumido:

  1. led-protocols/src/artnet.rs, `build_art_dmx` — o Net e escrito com
     `buf[15] = ((universe >> 8) & 0x7F)`. O `& 0x7F` deita fora o bit 15, portanto
     qualquer universo acima de 32767 e MASCARADO em silencio: 40000 (0x9C40) sai como
     0x1C40 = 7232. Nao ha erro, nao ha aviso no fio, e o pacote e valido.

  2. led-daemon-bin/src/output.rs:376 — a fronteira do ADR-0029 §7 RECUSA:
     "universo {u} fora da faixa do {proto} ({min}..={max})". O daemon esta protegido.

  3. led-player/src/main.rs:395 — o outro binario que fala Art-Net apenas AVISA
     ("likely a typo") e PROSSEGUE. O comentario acima declara a intencao:
     "Warn loudly; do not block (some rigs legitimately use high universes)".

  A divergencia e o problema, nao cada uma das metades. O argumento que o ADR-0029 §7
  usa para recusar — a bancada de 2026-07-23 mostrou que o universo errado DESLOCA A
  FITA sem erro nenhum — aplica-se ao player exactamente como ao daemon. E o player e
  o binario que fez a primeira luz e o burn-in, ou seja e o que esteve mais perto de
  hardware real.

  O ADR-0029 §7.1 ja nomeia a correccao NA ORIGEM (o mascaramento em `build_art_dmx`)
  como fatia propria. O que NAO estava nomeado em lado nenhum, e e o que esta entrada
  regista, e que os dois binarios aplicam politicas diferentes ao mesmo perigo fisico.
  Divergencias entre binarios apodrecem em silencio: ninguem as ve porque cada metade,
  lida sozinha, parece deliberada.

  Nao corrigido nesta revisao de proposito: escolher entre "o player passa a recusar"
  e "a origem passa a recusar e os dois herdam" e decisao de arquitectura, nao edicao.
review_by: "antes de qualquer uso do led-player contra o rig fisico (GS4.5)"
```

## TD-018 — A sintaxe obrigatoria do universo nao esta no `--help` do daemon

```yaml
td_id:     TD-018
title:     "O ADR-0029 §7 tornou `IP@UNIVERSO` obrigatorio em Art-Net/sACN, e o --help nao o menciona"
severity:  Low
status:    open
origin:    "Revisao A1 (porta de saida multi-controlador), 2026-08-17"
context: |
  Medido, nao presumido: `led-daemon --help` tem ZERO ocorrencias de `@`, e a unica
  linha com a palavra "universo" descreve o que vem do profile, nao a especificacao do
  endereco. Mas `OutputConfig` EXIGE o universo nos protocolos que o usam — sem ele o
  palco nao abre.

  Consequencia: o operador que leia a ajuda antes de correr nao descobre a sintaxe. So
  a aprende falhando. Isto e a superficie de descoberta desactualizada face ao codigo,
  e o `--help` e literalmente o unico sitio onde um operador escreve flags (foi esse o
  argumento que abriu o TD-015).

  Muito mitigado, e por isso Low: a mensagem de recusa e explicita e ensina a sintaxe —
  "o preset `{modelo}` usa {proto} e exige o universo — escreva `{endereco}@N`. Nao ha
  omissao: a bancada de 2026-07-23 mostrou que o universo errado desloca a fita sem
  erro nenhum". Quem falha uma vez fica a saber, e a saber PORQUE.

  Nao corrigido aqui porque a revisao A1 e read-only sobre produccao; e uma linha de
  texto no `--help`, e cabe na fatia que fechar o TD-017.
review_by: "fatia do TD-017"
```

## TD-019 — `linear_assignments` tem 170 e 3 canais escritos à mão, e é o caminho Art-Net/sACN do daemon

```yaml
td_id:     TD-019
title:     "O `led-player` sem `--profile` ainda endereca com `170`/`x3` e RGB a mao — e o fecho do lado do daemon (C2b) nunca foi capturado como evidencia"
severity:  Low
status:    open
origin:    "Inspeccao para o ADR-0030 (portas fisicas), 2026-08-30. Registado como DL-2 nesse ADR."
adr:       "ADR-0030 §Dividas registadas / DL-2"
evidence_ref: docs/evidence/td-019-enderecamento-no-fio-2026-09-13.md
negative_control: |
  M2 (output.rs:615 `color: ColorFormat::Rgb(self.rgb_order())`) reprova o teste no pixel 0:
  "esperava os 4 canais [50, 150, 0, 50], veio [100, 200, 50, 100]". ANTES do commit 09c135e
  a mesma mutacao passava os 18 testes — a assercao era `d.len() >= 126`, cega ao formato.
  M1 (output.rs:611 `pixels_per_universe: 170`) reprova na fronteira de universo.
  ATENCAO: o criterio B do closure_criteria abaixo esta STALE — manda repor PX_PER_UNIVERSE
  no led-player, constante que o daemon deixou de usar no C2b; mutar essa constante NAO pode
  reprovar este teste. Os controlos validos sao o M1/M2 acima.
context: |
  RECONCILIACAO 2026-09-13 — LEIA ISTO ANTES DO CORPO HISTORICO ABAIXO.

  O corpo original (preservado a partir de "SINTOMA") descreve o mundo ANTES do C2b da
  FASE C (2026-09-01). Foi medido hoje, ponto a ponto, e a maior parte ja nao se aplica.
  O historico fica porque explica PORQUE foi classificado High; o que muda e o presente.

  MEDIDO HOJE:

  a) Ponto 3 do corpo — FALSO hoje. `grep linear_assignments crates/led-daemon-bin/src/output.rs`
     devolve UMA linha, e e um COMENTARIO (`output.rs:599`) que documenta o proprio fecho:
     "Ate ao C2b o daemon chamava `led_player::linear_assignments`...". O daemon deixou de
     chamar a funcao; o endereçamento e pedido ao `led-hardware-profile` (ADR-0030 §8).

  b) Ponto 4 — a funcao sobrevive, o defeito nao. `rgb_order()` ainda faz
     `Rgbw(o, _) => o` (`output.rs:629-634`), mas tem ZERO chamadores em producao: o unico
     e `output.rs:1249`, e o `mod tests` abre em `:1031`. O colapso RGBW->RGB nao pode
     acontecer no fio por esta rota.

  c) Ponto 5 — a assimetria "a tres linhas de distancia" foi resolvida pelo C2b: os tres
     protocolos pedem o endereçamento ao dono. O SEGUNDO EIXO do `severity_rationale`
     ("os dois binarios passam a ter semanticas diferentes") caiu com ela.

  d) Ponto 6 — a alcancabilidade via `generic-sk6812-rgbw-sacn` dependia do
     `linear_assignments` no arm do sACN. Removido esse, o mecanismo desapareceu.

  e) Ponto 7 — a FASE C afirma que o gate passou a cobrir, COM falsificacao medida
     (reintroduziu o defeito; reprovaram dois testes, incluindo o gate estrutural da GS4.4).
     Nao verificado hoje: e afirmacao do changelog, nao artefacto.

  O QUE CONTINUA ABERTO, e e outra coisa: o ramo `None` do `led-player`
  (`main.rs:303-308`) — sem `--profile`, ainda usa
  `linear_assignments(px, 0, first_universe, RgbOrder::Rgb)`, ou seja `170`/`x3` a mao e
  RGB forcado. O changelog da FASE C ja o tinha nomeado como "fora do que o TD-019
  descreve". A entrada passa a descrever ISTO.

  E UMA CORRECCAO A DUAS FONTES: o changelog da FASE C escreve "TD-019 no `led-player`
  SEM `--profile`" — a flag EXISTE (`main.rs:158`) e o ramo `Some` honra-a ponta a ponta
  (`:303` devolve `(layout, calibration, profile_color)`, `:310` usa `led_hardware_profile`,
  `:322` valida, `:333` chama `hwp::compile_layout`). O que nao honra e o ramo `None`.

  PORQUE CONTINUA `open` E NAO `closed`: o `audit_gate.py` exige, para `closed`, um
  `evidence_ref` que aponte para um ficheiro EXISTENTE com `N passed; 0 failed` e `N > 0`
  (regras 2 e 6 do docstring de `scripts/audit_gate.py`), mais linhas `watched:` que fixam o
  conteudo dos source_files (R4.1; o `git-hash:` deixou de servir de frescura).
  [2026-10-07] Esta frase sobre a falta de artefacto e anterior a 2026-09-13: hoje existem
  `docs/evidence/td-019-*.md` e o `evidence_ref` acima aponta para um deles. A correccao aterrou
  em codigo; a PROVA nunca foi capturada. Isto e o gate a funcionar, nao uma omissao:
  neste repositorio `closed` significa "provado fechado com artefacto", nao "acreditamos
  que esta corrigido".

  ESTADO DOS CAMPOS ABAIXO — todos escritos pre-C2b, e nenhum reescrito de propósito
  (o historico explica o raciocinio; este bloco diz o que dele caiu):

  - `mitigation_now`: descreve quando o defeito "acorda" NO DAEMON — caminho que ja nao
    existe. A mitigacao real hoje e outra: o daemon recusa arrancar sem `--profile`.
  - `not_fixed_because` (c): dizia que a correccao certa era consequencia do ADR-0030 §6,
    "quando a reparticao tiver um so dono". SATISFEITO — o C2a poe o nucleo em
    `led-hardware-profile::reparticao` e o daemon passa a chamador.
  - `required_fix` 1: SATISFEITO (§6 implementado). `required_fix` 2: satisfeito PARA O
    DAEMON (deixou de chamar a funcao); a funcao continua no `led-player` com a mesma
    assinatura. `required_fix` 3: NAO FEITO — o gate textual da GS4.4 continua a ler tres
    ficheiros (`output.rs`, `stage.rs`, `run.rs`) e `led-player/src/lib.rs` fica de fora.
    E este o unico item do `required_fix` que sobrevive inteiro.
  - `closure_criteria` A–D: continuam validos como critérios, mas foram escritos contra o
    defeito do daemon. O (C) — comparar o endereçamento do player com o do daemon para o
    mesmo profile — foi coberto pela mutacao cruzada do C2a, sem artefacto capturado.

  ---- CORPO HISTORICO (pre-C2b, 2026-08-30) — preservado, ja nao descreve o presente ----

  SINTOMA. O `led-player` tem valores fisicos escritos a mao no caminho de saida, e o
  daemon usa esse caminho para Art-Net e sACN. Dois campos que o `HardwareProfile`
  declara — `pixels_per_universe` e `color` — nao chegam ao fio por esta rota.

  Provado por leitura de codigo, nao presumido, e nao executado:

  1. crates/led-player/src/lib.rs:297-312 — `linear_assignments`:
       `const PX_PER_UNIVERSE: usize = 170;  // 510 / 3`
       `universe: first_universe + (i / PX_PER_UNIVERSE) as u16`
       `channel:  ((i % PX_PER_UNIVERSE) * 3) as u16`
       `format:   order.into()`
     O 170 e o *3 estao escritos a mao. E a assinatura recebe `order: RgbOrder` — nao
     `ColorFormat`. Nao e um argumento que o chamador se esqueceu de passar: e um
     parametro que a API NAO EXPOE. Mesma forma do TD-016.

  2. crates/led-core/src/types.rs:141-146 — `impl From<RgbOrder> for ColorFormat` devolve
     sempre `ColorFormat::Rgb(o)`. Logo `format: order.into()` e SEMPRE tres canais.

  3. crates/led-daemon-bin/src/output.rs:28 — `use led_player::linear_assignments;`
     Chamado em :713 (Art-Net) e :724 (sACN), com `cfg.rgb_order()` como quarto argumento.

  4. crates/led-daemon-bin/src/output.rs:569-574 — `rgb_order()` faz
     `ColorFormat::Rgbw(o, _) => o`: descarta o RGBW E o `WhiteMode`.

  5. CONTRASTE DENTRO DO MESMO `match`. O arm DDP (:700-707) passa `cfg.color` inteiro
     a `DdpOutput::with_limits`, mais `cfg.pixels_per_universe`. O DDP honra; o
     Art-Net/sACN nao. A assimetria esta a tres linhas de distancia.

  6. ALCANCAVEL, nao hipotetico. O preset `generic-sk6812-rgbw-sacn`
     (presets.rs:178-197) declara `protocol: Sacn`, `color: Rgbw(Grb, MinSubtract)` e
     `pixels_per_universe: 128`. O validador do ADR-0018 so recusa RGBW quando o
     protocolo e DDP (validate.rs:181, `caps.protocol == Protocol::Ddp`) — nao ha guarda
     nenhuma para RGBW sobre sACN. O preset valida limpo e chega ao arm do sACN.

  7. O GATE NAO COBRE. `nenhum_valor_fisico_esta_escrito_a_mao_no_caminho_da_saida`
     (led-daemon-bin/tests/wled_driver.rs:395) le exactamente tres ficheiros —
     `output.rs`, `stage.rs`, `run.rs` (linhas 397-399). O `led-player/src/lib.rs` esta
     fora, e e onde os numeros vivem. O gate criado na GS4.4 para impedir esta classe
     nao a ve.
impact: |
  Com `generic-sk6812-rgbw-sacn` o daemon produziria, no fio: tres canais por pixel em
  vez de quatro, e 170 pixels por universo em vez dos 128 declarados. O endereco de
  cada pixel a partir do primeiro fica errado, e o die branco da fita nunca acende.

  E a mesma familia do `RgbOrder` (GS4.3), do MTU (GS4.4) e do TD-016: campo declarado
  que o fio ignora. E, como esses, NAO da palco escuro — da uma fita que acende com as
  cores e as posicoes trocadas, que e mais caro de diagnosticar porque parece funcionar.

  Segundo eixo, e e o que o torna High e nao Medium: os dois binarios que falam com
  hardware passam a ter semanticas diferentes para o mesmo profile. O DDP honra o
  `ColorFormat` e o `pixels_per_universe`; o Art-Net/sACN nao. Divergencias entre
  caminhos apodrecem em silencio — cada metade, lida sozinha, parece deliberada.
severity_rationale: |
  RECLASSIFICADO 2026-09-13: High -> Low. Os DOIS eixos do argumento original cairam,
  e nao por opiniao — por medicao (ver RECONCILIACAO em `context`).

  - Eixo 1 ("valor fisico a mao num caminho de saida do daemon"): o daemon deixou de
    chamar `linear_assignments` (`output.rs:599` e so um comentario), e `rgb_order()`
    tem zero chamadores em producao. O caminho descrito nao existe.
  - Eixo 2 ("os dois binarios com semanticas diferentes para o mesmo profile"): resolvido
    pelo C2b — os tres protocolos pedem o endereçamento ao dono.

  Comparado pelo mesmo metodo do ledger, contra o que RESTA (o ramo `None` do
  `led-player`):

  = TD-018 (Low), e na verdade MELHOR mitigado. O TD-018 e Low porque a mensagem de
    recusa ensina o operador. Aqui a mitigacao e mais forte: o `led-daemon` — o binario
    que faz show — RECUSA ARRANCAR sem `--profile` desde a GS4.4 (exit 2). Chegar ao
    defeito exige usar o binario legado E omitir a flag.
  < TD-017 (Medium): la a divergencia daemon/player esta VIVA. Aqui o lado do daemon
    esta corrigido em codigo; sobra o fallback opcional do binario legado.

  NAO e zero, e e por isso que nao proponho `closed` nem apagar: um `RgbOrder` errado e
  SILENCIOSO — vermelho acende verde, sem erro nenhum. E a classe que a FASE C encontrou,
  agora reduzida a um caminho que o operador tem de escolher explicitamente.

  ---- ARGUMENTO ORIGINAL (pre-C2b) — preservado, sustentava o High que ja nao se aplica ----

  Classificado por comparacao com o ledger, nao por intuicao.

  = TD-016 (High): valor fisico escrito a mao num caminho de saida, num parametro que a
    API nao expoe, latente hoje e produtor de saida errada-mas-plausivel quando activa.
    A forma e a mesma; aqui sao DOIS campos declarados em vez de um.
  > TD-017 (Medium): la a divergencia daemon/player e uma escolha DELIBERADA e
    documentada no codigo ("Warn loudly; do not block"). Aqui nada e deliberado — e uma
    constante escrita a mao que ignora um campo declarado.
  > TD-018 (Low): nao ha mitigacao. O TD-018 e Low porque a mensagem de recusa ensina o
    operador. Aqui nao ha recusa, nao ha aviso, e nada no ecra o denuncia.
mitigation_now: |
  Nenhuma necessaria hoje, e o defeito e LATENTE, nao activo:

  - os quatro presets validados ou usados em hardware — `esp32-devkit-wled-artnet`,
    `esp32-poe-wled-ddp`, `falcon-f16v3-sacn`, `advatek-pixlite16-sacn` — declaram todos
    `pixels_per_universe: 170` e cor RGB, que e exactamente o que o codigo assume;
  - o unico preset RGBW+sACN do catalogo (`generic-sk6812-rgbw-sacn`) nunca foi corrido
    contra hardware;
  - o caminho DDP, que e o validado em hardware (94/94 frames, 2026-07-20), NAO passa
    por aqui.

  Ou seja: o defeito so acorda quando alguem correr o daemon com um preset cujo
  `pixels_per_universe` seja diferente de 170, ou com RGBW em Art-Net/sACN.
not_fixed_because: |
  Tres razoes, e nenhuma e falta de tempo:

  a) E ANTERIOR a FASE C. Nao foi introduzido pelo ADR-0030; foi encontrado por ele.
     Corrigi-lo dentro da etapa documental misturaria duas preocupacoes no mesmo diff.
  b) E CODIGO DE PRODUCAO, e a etapa que o encontrou era read-only por directiva.
  c) A CORRECCAO CERTA E CONSEQUENCIA DO ADR-0030 §6, nao independente dele. Quando a
     reparticao tiver um so dono (`led-hardware-profile`), o 170 escrito a mao deixa de
     ter onde viver. Corrigi-lo agora, isolado, criaria uma segunda implementacao da
     regra que o §6 existe para unificar — exactamente o que este repositorio recusa.
required_fix: |
  Pre-condicoes, por ordem:

  1. ADR-0030 §6 implementado: `led-hardware-profile` como fonte normativa unica do
     enderecamento, e o daemon a consumi-lo em vez de construir o layout inline.
  2. `linear_assignments` deixa de receber `RgbOrder` e passa a receber o que o profile
     declara — ou desaparece, absorvida pelo `compile_layout`. A segunda hipotese e a
     preferivel, e e a que o §6 aponta.
  3. O gate `nenhum_valor_fisico_esta_escrito_a_mao_no_caminho_da_saida` passa a incluir
     `led-player/src/lib.rs` nas suas FONTES. Sem isto a correccao nao fica protegida
     contra reincidencia, e foi a ausencia deste ficheiro que deixou o defeito crescer.
closure_criteria: |
  Fecha quando TODAS as quatro se verificarem:

  A) Um teste discriminante le os datagramas de um socket real com o preset
     `generic-sk6812-rgbw-sacn` e afirma QUATRO canais por pixel e 128 pixels por
     universo. Contar so canais nao chega — tem de afirmar tambem a fronteira do
     universo, senao passa com o 170 ainda la.
  B) CONTROLO NEGATIVO OBRIGATORIO: uma mutacao no ponto que o daemon REALMENTE usa tem de
     REPROVAR esse teste. Dois, ambos medidos em 2026-09-13 (ver `evidence_ref`):
       M1 · output.rs:611 `pixels_per_universe: 170`        -> reprova na fronteira
       M2 · output.rs:615 `color: Rgb(self.rgb_order())`    -> reprova no pixel 0
     Um teste que so afirmasse "sai RGBW" passaria com a fronteira de universo errada; um
     que so afirmasse a fronteira passa com o formato colapsado — foi esse o falso-verde
     fechado no commit 09c135e. Sao precisos os dois.

     REENDERECADO 2026-09-13, e a exigencia NAO foi baixada. A redaccao anterior mandava
     repor o `PX_PER_UNIVERSE = 170` (ou o `* 3`) do `led-player`. Depois do C2b o daemon
     deixou de chamar `linear_assignments`, logo essa mutacao NAO pode reprovar o teste do
     daemon: um controlo negativo que nao reprova nao e um controlo, e seguir a instrucao a
     letra produzia um verde vazio (KB-012) — a forma exacta do defeito que este TD regista.
     O `led-player` continua coberto, pelo criterio (D), que e onde essa constante vive.
  C) Um teste que compare o enderecamento produzido pelo `led-player` e pelo
     `led-daemon-bin` para o MESMO profile e o MESMO show, e que reprove se divergirem.
     E o gate do ADR-0030 §8, e e o que impede a divergencia de voltar.
  D) O gate textual da GS4.4 cobre `led-player/src/lib.rs` e reprova com `170` ou `* 3`
     fora de comentario nesse ficheiro.

  Mais `evidence_ref` e `negative_control` no schema de fecho (KB-012), como qualquer
  entrada `closed` deste ledger.
review_by: |
  ACTUALIZADO 2026-09-13 — a proibicao anterior mudou de NATUREZA, nao caiu.

  Dizia: "NAO correr o daemon contra hardware com um preset de pixels_per_universe != 170
  ou com RGBW em Art-Net/sACN". A razao era que o daemon produziria bytes errados. Essa
  razao acabou: o C2b poe o endereçamento no `led-hardware-profile` e o daemon honra
  `pixels_per_universe` e `ColorFormat` nos tres protocolos.

  O que RESTA nao e um defeito de software, e a AUSENCIA DE VALIDACAO FISICA — e a FASE C
  diz isso por escrito: "NAO esta provado que um controlador real os aceita... Validacao
  fisica PENDENTE", com o rig offline. Portanto:

  - `pixels_per_universe != 170` e RGBW sobre Art-Net/sACN passam a ser SUPORTADOS EM
    SOFTWARE e NUNCA OBSERVADOS EM HARDWARE. Correr isso contra o rig e uma PRIMEIRA VEZ,
    com o risco de uma primeira vez — nao a repeticao de um defeito conhecido.
  - Continua PROIBIDO usar o `led-player` sem `--profile` contra uma fita GRB ou RGBW: e o
    ramo `None` (`main.rs:303-308`), que forca `RgbOrder::Rgb`, e a falha e SILENCIOSA.
  - O gate da GS4.4 continua a nao cobrir `led-player/src/lib.rs` (`required_fix` 3), logo
    nada impede a reincidencia nesse ficheiro.
```

## TD-020 — A guarda de monotonia do `SharedClock` nao e atomica, e o relogio do show pode recuar

```yaml
td_id:     TD-020
title:     "`now_ms` faz load-calcula-store em vez de `fetch_max`: uma perda de actualizacao deixa um leitor observar o relogio a andar para tras"
severity:  High
status:    closed
closed_by: "13d2f41 (2026-09-17) — `load`/`max`/`store` substituido por `fetch_max(AcqRel)`; detector endurecido no mesmo ficheiro."
evidence_ref: docs/evidence/td-020-reverificacao-2026-09-26.md
required_test: concurrent_readers_never_see_rewind_during_correction
source_files: crates/led-hal/src/shared_clock.rs
negative_control: |
  DOIS controlos, e o segundo e o que impede o detector de ser teatro.

  A) O DEFEITO REPOSTO. Com a versao de tres operacoes (`load`/`max`/`store`) e o detector
     endurecido: 10 execucoes, 10 VERMELHAS. Mensagem verbatim —
     "ronda 2: um leitor viu o relogio RECUAR 1 ms sob correccao concorrente
     (8 leitoras x 20000 leituras)". Com `fetch_max`: 10 execucoes, 10 VERDES, mesmos
     parametros. Isto satisfaz o criterio A do `review_by` (o teste tem de reprovar de
     forma FIAVEL com o defeito presente — 1-em-30 nao serve).

  B) A AMPLITUDE DESLIGADA, COM O DEFEITO PRESENTE. Com a versao de tres operacoes E
     `AMPLITUDE_MS = 0` (a thread de correccao continua a girar, mas o offset nunca muda):
     10 execucoes, **0 vermelhas**. Sem este controlo, "o detector dispara" e "o detector
     tem 3,2 milhoes de iteracoes" seriam indistinguiveis, e ninguem saberia se a thread de
     correccao faz trabalho ou e decoracao. Ela faz: e a alternancia do offset que impede
     `adjusted` de voltar a dominar `prev` e mascarar a escrita obsoleta.

  UMA PREVISAO MINHA FALSIFICADA, registada em vez de apagada: eu previa que o recuo teria
  a magnitude de `AMPLITUDE_MS`. O recuo medido e de **1 ms** — a granularidade de `wall`.
  A amplitude nao cria magnitude; cria a condicao em que a perda aflora. O comentario do
  codigo foi reescrito para o mecanismo medido ANTES de o fix ser aplicado.
origin:    "Observado na fatia 1-A do ADR-0031 (2026-09-10). NAO e regressao dessa fatia — ver PROVA DE ALHEAMENTO."
context: |
  SINTOMA. `cargo test --workspace` reprovou numa de duas medicoes, em
  `shared_clock::tests::concurrent_readers_never_see_rewind_during_correction`
  (`crates/led-hal/src/shared_clock.rs:198`), com a mensagem
  "a reader observed a backward jump under concurrency". A segunda medicao deu
  1131 passed / 0 failed. Em isolamento: 10 execucoes, 10 verdes.

  CAUSA, lida no codigo e nao inferida do sintoma. `crates/led-hal/src/shared_clock.rs`,
  `pub fn now_ms` (linhas 78-81):

      let prev = self.last_now.load(Ordering::Acquire);
      let next = adjusted.max(prev);
      self.last_now.store(next, Ordering::Release);
      next

  Sao tres operacoes atomicas separadas, nao um read-modify-write. E a perda de
  actualizacao classica: a thread A le `prev`, a thread B le o MESMO `prev`, B calcula
  um `next` maior e guarda-o, e A guarda por cima o seu `next` menor. Quem ja devolveu
  o valor maior le na iteracao seguinte um `last_now` rebaixado e devolve um valor
  MENOR que o anterior — o recuo que a assercao apanha.

  `AtomicU64::fetch_max` (estavel desde o Rust 1.45) faz a mesma coisa num so RMW e
  fecha a janela. NAO foi aplicado: e `led-hal`, e fora do escopo da fatia que o
  encontrou.

  PRECONDICAO DO DEFEITO, medida e nao suposta. O recuo exige que `adjusted` DESCA,
  ou seja um `set_offset_ms` para tras concorrente com leituras. Sem isso `adjusted`
  e monotono por thread e `max(adjusted, prev)` nunca regride, mesmo com o `store` a
  ser pisado. Por isso o defeito e probabilistico e so aparece sob contencao — foi
  visto sob `cargo test --workspace` (paralelo) e nunca em isolamento.

  PROVA DE ALHEAMENTO a fatia 1-A do ADR-0031 (tres factos independentes):

  1. O diff da fatia toca 0 ficheiros em `crates/led-hal/`.
  2. `crates/led-hal/Cargo.toml` NAO declara `led-daemon-bin` nem `led-console-bin`
     (grep exit 1). Nao existe caminho de dependencia por onde a alteracao pudesse
     alcancar este crate.
  3. O mesmo teste passou na baseline `e6096ed` (suite serial, 1128 passed).

  POR QUE `High`, e o que baixaria a classificacao. A propriedade que o codigo declara
  — o comentario diz "Monotonicity: never go backward", e o teste chama-lhe "the show
  clock never rewinds" — NAO e garantida pela implementacao. `SharedClock` e o relogio
  usado pelo `net_time` (sincronizacao multi-no) e pelo `Pacing::Absolute` do
  `led-player`, e `net_time::sync_to` e exactamente o caminho que aplica correccoes
  para tras. A correccao e de uma linha.

  ALCANCABILIDADE EM PRODUCAO: **NAO MEDIDA**. O rig multi-no nunca foi energizado, e
  num show de um so no `set_offset_ms` nao e chamado durante a reproducao. Se a
  auditoria decidir que "declarado mas nao alcancavel hoje" pesa mais que "invariante
  declarado e falso", isto desce a Medium. Registado a High para que a decisao seja
  tomada por alguem e nao por omissao.

closure_criteria: |
  Fecha quando as tres se verificarem:

  A) `now_ms` usa um read-modify-write atomico unico (`fetch_max`) em vez de
     load/max/store.
  B) CONTROLO NEGATIVO OBRIGATORIO: repor o `load`+`store` tem de REPROVAR
     `concurrent_readers_never_see_rewind_during_correction`. Como o defeito e
     probabilistico, o controlo tem de ser repetido N vezes e reprovar em pelo menos
     uma — e o N usado tem de ficar escrito na evidencia. Um controlo que corra uma
     vez e passe NAO prova nada (KB-012).
  C) O teste corre em `cargo test --workspace` (paralelo, com contencao), nao so
     isolado — foi a contencao que o revelou, e um gate que so corre sozinho voltaria
     a nao o ver.

  Mais `evidence_ref` e `negative_control` no schema de fecho, como qualquer entrada
  `closed` deste ledger.
review_by: "antes de qualquer trabalho que dependa de sincronizacao multi-no (net_time / SyncedCluster), e antes do G4 com mais de um controlador energizado."
```

## TD-021 — O `led-console-bin` nao compila em Windows: importa um modulo `#[cfg(unix)]` do daemon

```yaml
td_id:     TD-021
title:     "`limits.rs` deriva `MAX_BODY` e `BACKOFF_MAX` de `led_daemon_bin::server`, que so existe em unix (IPC sobre UDS) — E0433 no Windows"
severity:  Medium
status:    closed
closed_on: 2026-11-25
closed_by: "PR #63 (fix/td-021-windows-consts, head 331914e), mergeado na main por squash em 6ce4ade. CI do #63 lida no log, job a job: run 45631768474 (331914e), job windows (allow-failure) 139266575158 — build sem erros, `cargo test --workspace --locked --no-fail-fast` 107 binários · 1078 passed; 0 failed; 9 ignored, clippy -D warnings sem erros; os 6 obrigatórios verdes no mesmo run (ubuntu-24.04 1186/0/9, macos-26 1190/0/9, miri, debt gate, gate suite, contrato TS)."
evidence_ref: docs/evidence/td-021-windows-2026-11-25.md
required_test: generate_produces_distinct_working_identities
source_files: crates/led-daemon-bin/src/limits.rs, crates/led-console-bin/src/limits.rs, crates/led-show-recorder/src/signing.rs
negative_control: |
  O mesmo job windows (allow-failure) vermelho antes de cada camada da correção, lido no log job a job:
  camada 1 — run 44972169387, job 137054117029 (7aeec49): 3x error[E0433] «cannot find `server` in
  `led_daemon_bin`» em led-console-bin/src/limits.rs:8, :36, :47.
  camada 2 — run 45276720871, job 138050310955 (f574ca2): o_typescript_versionado_e_exatamente_o_gerado
  (CRLF no checkout, sem .gitattributes).
  camada 3 — run 45278965537, job 138058062748 (683cda4): um_no_em_falha_nao_derruba_os_outros_e_a_perda_e_atribuida
  (nó morto 127.0.0.1:1 sem erro no send UDP do Windows).
  camada 4 — run 45512667325, job 138864078249 (09e8cd6, --no-fail-fast): o required_test
  `generate_produces_distinct_working_identities` FAILED em signing.rs:366 com «os entropy: Os { code: 3,
  kind: NotFound }» (62 passed; 1 failed), mesma imagem windows-2025-vs2026 e rustc 1.100.0 do verde.
  Controlos locais da correção B (M1, M2, N1, N2, N3/N3b, CRLF), todos vermelhos: registados pelo
  operador em ~/lumyx-evidence/2026-11-22-td021/ciclo6/. Excertos no evidence_ref, secção 2.
# As fugas E1–E4 e o falso vermelho F1 (Gauntlet ronda 3 da correção B) passaram para o TD-035 (open),
# para continuarem vigiadas pelo audit_gate depois deste fecho.
fix_ref:   "branch fix/td-021-windows-consts (2026-11-22/23): modulo `led_daemon_bin::limits` SEM cfg, com MAX_LINE e REPLY_TIMEOUT; `server` reexporta-os (`pub use crate::limits::{MAX_LINE, REPLY_TIMEOUT}`), portanto `server::MAX_LINE` continua a ser o MESMO objeto; `led-console-bin/src/limits.rs` deriva de `limits::*`. Valores inalterados (64 KiB, 5 s). Evidencia em ~/lumyx-evidence/2026-11-22-td021/."
pending_gate: |
  2.a CAMADA (2026-11-23, decisao do CIO): fora de unix, `led-daemon` (exit 2, o mesmo da
  recusa do `led-console`) e `ledctl` (exit 3 = «nao consigo falar com o socket», tabela
  SAIDA do ledctl) RECUSAM arrancar: «requer unix (canal de controlo UDS, ADR-0014)». Zero
  funcionalidade nova no Windows. `AJUDA` do led-console e o import de `SystemPacer` em
  tests/e2e_output.rs levam `#[cfg(unix)]` (sem `allow`). Medido em x86_64-pc-windows-gnu:
  `cargo check` e `cargo clippy -D warnings`, `--workspace --all-targets` -> exit 0, 0 erros,
  0 avisos (~/lumyx-evidence/2026-11-22-td021/camada2/win-*-2.log). Unix: led-daemon-bin +
  led-console-bin 330 passed / 0 failed (= baseline bc01fd6), clippy -D warnings exit 0.
  CRITERIO DE FECHO: o job `windows (allow-failure)` VERDE na CI, lido no log (nao no
  icone), num run da branch do fix. NAO fecha antes disso. Prazo de verificacao:
  2026-12-07 — passado esse dia sem o job lido verde, o TD volta a ser decisao do operador.
  O gnu NAO e o msvc do runner: o verde local e necessario, nao suficiente.
  3.a CAMADA (2026-11-23) — 2.a FALHA DO JOB, lida no log: run 45276720871, job
  138050310955 (sha f574ca2). O workspace COMPILA em msvc (as camadas 1 e 2 confirmadas no
  runner); falha o teste `o_typescript_versionado_e_exatamente_o_gerado`
  (led-console-bin/tests/contract_gate.rs): o checkout do runner tem core.autocrlf, o repo
  nao tinha .gitattributes, e o `include_str!` do .ts versionado leva CRLF enquanto o gerador
  emite LF. Nao e divergencia de conteudo. O diagnostico apontava a «linha 1», o que escondia
  a causa (`.lines()` ignora o \r e o `unwrap_or(0)` caia na linha 1).
  CORRECAO: (a) `.gitattributes` na raiz: `crates/led-console-bin/contract/*.ts text eol=lf`;
  (b) o diagnostico desse teste diz «a diferenca esta so nos fins de linha (CRLF vs LF)» quando
  todas as linhas coincidem por `.lines()`. A comparacao `gerado != TS_VERSIONADO` NAO mudou —
  o gate continua byte a byte. Controlo negativo [VERIFICADO]: .ts convertido para CRLF
  (278 linhas) -> o teste reprova com a mensagem nova (15 passed; 1 failed, exit 101);
  restaurado, `git diff --exit-code` 0 (~/lumyx-evidence/2026-11-22-td021/ciclo4/).
  Os restantes testes do job windows depois deste: NOT_MEASURED ate ao proximo run.
  3.a FALHA DO JOB (2026-11-24), lida no log: run 45278965537, job 138058062748 (sha
  683cda4; o run diz `success` so porque o job e continue-on-error). O contract_gate ja
  nao aparece como falha. Reprova `output::tests::um_no_em_falha_nao_derruba_os_outros_e_a_perda_e_atribuida`
  (led-daemon-bin lib, output.rs:1072): «a condicao de no morto NAO foi estabelecida em
  392091 envios: o alvo 1 (127.0.0.1:1) nunca acusou erro» — estado
  [(…:57083, 392091, 0), (127.0.0.1:1, 392091, 0), (…:57085, 392091, 0)]. Binario
  `led-daemon-bin` lib: 104 passed; 1 failed. A guarda de premissa do C0 (2026-08-17)
  funcionou: no Windows o ICMP port-unreachable nao chega ao `send` como erro, e o teste
  reprova em vez de passar vacuamente. A tabela de portabilidade do C0 media Ubuntu e
  macOS, nunca Windows. NAO corrigido neste ciclo (a correcao e decisao: tecnica de no
  morto para Windows ou gate de plataforma no teste). Medida desta ronda, so no job
  windows do ci.yml: `cargo test --workspace --locked --no-fail-fast`, para o proximo run
  listar TODAS as falhas Windows (o cargo parava no primeiro binario a reprovar; os
  binarios a seguir ao led-daemon-bin lib = NOT_MEASURED neste run). Log:
  ~/lumyx-evidence/2026-11-22-td021/ciclo5/job-138058062748-failed.log.
  4.a FALHA DO JOB (2026-11-24), lida no log com --no-fail-fast: run 45512667325, job
  138864078249 (sha 09e8cd6): 105 binarios ok, 2 FAILED. Corrigidas neste ciclo (ciclo6):
  (A) `output::tests::um_no_em_falha_nao_derruba_os_outros_e_a_perda_e_atribuida`
  (led-daemon-bin, output.rs): passa a `#[cfg(unix)]`, com os 2 helpers (`ALVO_MORTO`,
  `enviar_ate_o_no_morrer`), cujo unico consumidor e esse teste. Decisao do CIO: a premissa
  do no morto (C0) so foi medida em Ubuntu/macOS e o led-daemon recusa arrancar fora de
  unix (f574ca2). PERDA DE COBERTURA REGISTADA: o isolamento por no (ADR-0029 §5) NAO e
  exercitado no Windows. Os irmaos em tests/e2e_output.rs e tests/estado_por_alvo.rs ja
  eram so-unix. Logica de producao intocada.
  (B) `signing::tests::generate_produces_distinct_working_identities` (led-show-recorder):
  DEFEITO DE PRODUCAO — `ShowSigner::generate()` lia `/dev/urandom`, que nao existe no
  Windows. Passa a `getrandom::fill` (dep directa getrandom 0.3, feature `std`; o lock so
  ganha a aresta, 0.3.4 ja la estava). Assinatura publica inalterada, sem fallback. Accept
  N3 + emenda com modelo de ameaca: ~/lumyx-evidence/2026-11-22-td021/ciclo6/accept-B.md.
  Testes novos: `from_seed_depende_de_cada_byte_da_semente`,
  `getrandom_usa_o_backend_por_omissao` (check-cfg no [lints.rust] do crate),
  `generate_usa_getrandom_e_nao_ha_cfg_em_producao` (normaliza CRLF — F2 da ronda 3).
  Controlos negativos [VERIFICADOS], todos reprovam: M1 semente a zeros · M2 volta o
  /dev/urandom · N1 from_seed zera seed[4..] · N2 RUSTFLAGS --cfg getrandom_backend="rdrand"
  · N3/N3b atributo cfg em producao · ficheiro em CRLF sem a normalizacao. N4 (`? ;`) passa.
  Gauntlet: 3 rondas N3; a 3.a nao fechou e o CIO escolheu commit com divida (opcao 3).
  DIVIDA ABERTA (fugas DENTRO do modelo de ameaca, confirmadas por mutacao executada pelo
  falsifier, ~/lumyx-evidence/2026-11-22-td021/ciclo6/falsifier-r3/E*.log, F1.log — os 15
  testes do crate ficam verdes em cada uma):
    E1 `getrandom::fill(&mut seed[..16])?` — so 128 bits da semente vem do SO.
    E2 `if getrandom::fill(&mut seed).is_err() { seed[..16] = <relogio> }` — fallback ao relogio.
    E3 `let _ = getrandom::fill(&mut seed);` — erro engolido, semente a zeros em silencio.
    E4 `getrandom::fill(&mut seed)?` seguido de `seed[..16]` sobrescrito com o relogio.
    F1 (falso vermelho) `use getrandom::fill;` + `fill(&mut seed)?` reprova o teste estrutural.
  Fora do modelo (revisao do PR + security-guardian, nao testes): generate() isco sob
  cfg(test), corpo isco em comentario, modulo local/alias chamado getrandom.
  NOT_MEASURED: caminho de erro do getrandom (sem ponto de injeccao); Windows msvc ate ao
  proximo run do job windows lido no log. Status continua pending-verification.
  FECHO (2026-11-25): run 45631768474, job 139266575158 (331914e) — o job windows VERDE, lido
  no log: build sem erros, 107 binarios 1078 passed / 0 failed / 9 ignored, clippy sem erros.
  PR #63 mergeado em 6ce4ade. E1–E4 e F1 movidos para o TD-035.
  HISTORICO (1.a camada, bc01fd6), mantido como registo:
  Controlo negativo ja registado: run 44972169387 (sha 7aeec49), job 137054117029 =
  failure com 3x error[E0433] «cannot find `server` in `led_daemon_bin`» em
  crates\led-console-bin\src\limits.rs:8, :36, :47 — «could not compile `led-console-bin`
  (lib) due to 3 previous errors». O verde e o mesmo job depois do fix.
  RISCO CONHECIDO para este criterio [INFERIDO, medido em x86_64-pc-windows-gnu e nao em
  msvc]: `cargo check --workspace --all-targets --target x86_64-pc-windows-gnu --keep-going`
  sobre a arvore do fix compila o `led-console-bin` (0 erros) mas deixa 4 erros distintos no
  `led-daemon-bin`, que o job windows (`cargo build --workspace --all-targets`) vai
  encontrar a seguir, porque o run 44972169387 parou no primeiro crate:
    - bin `led-daemon` (src/main.rs:236-245): E0433 `ControlPlane`, E0433 `Server`
      (re-export `#[cfg(unix)]` em lib.rs:50), E0425 `run::run_with_control` (run.rs:477);
    - bin `ledctl` (src/bin/ledctl.rs): E0601 sem `main` — o ficheiro e `#![cfg(unix)]`.
  Mais 1 aviso `dead_code` (`AJUDA`, led-console-bin/src/main.rs:32) que o passo
  `clippy -D warnings` do job tornaria erro. Sao a raiz ADR-0014 (UDS) descrita abaixo, nao
  este fix — e nao foram corrigidos aqui (fora do accept). Log:
  ~/lumyx-evidence/2026-11-22-td021/wincheck-keepgoing.log.
origin:    "Observado no job `windows (allow-failure)` do PR #5, run 34683654404 (SHA 51d8241, 2026-09-12). NAO e regressao desse PR — ver PROVA DE ALHEAMENTO."
context: |
  SINTOMA, lido do log da CI e nao inferido:

      error[E0433]: cannot find `server` in `led_daemon_bin`
      crates/led-console-bin/src/limits.rs:8, :36, :47

  CAUSA (corrigida em 2026-11-23): o console derivava `MAX_BODY`, `BACKOFF_MAX` e
  `http_timeout()` de `led_daemon_bin::server::{MAX_LINE, REPLY_TIMEOUT}`, e o modulo
  `server` e `#[cfg(unix)]`. As constantes nao sao IPC sobre UDS — sao limites — mas viviam
  dentro do modulo que o e. Fix: modulo `limits` sem cfg; o `server` reexporta.
  O texto abaixo e o diagnostico original (2026-09-12), mantido como registo.

  CAUSA, lida no codigo. `crates/led-daemon-bin/src/lib.rs:37-38`:

      #[cfg(unix)]
      pub mod server;

  e o mesmo gate no re-export da linha 48. As duas constantes que o console consome vivem
  DENTRO desse modulo — `MAX_LINE` em `server.rs:35` e `REPLY_TIMEOUT` em `server.rs:42` —
  e nenhuma tem `cfg` proprio: herdam o do modulo. O gate e correcto na origem: o `server`
  e o IPC sobre **UDS**, que nao existe em Windows. O que nao e cross-plataforma e o
  **consumidor**: o `led-console-bin` nao declara gate nenhum e e compilado em todas as
  plataformas da matriz.

  EXTENSAO MEDIDA (grep, nao estimada). Cinco referencias a `led_daemon_bin::server` em
  `limits.rs`, das quais o compilador nomeia **tres** — `:8`, `:36`, `:47`. As outras duas
  (`:74`, `:88`) estao dentro do `mod tests`, que comeca em `:67`. Mais **4 ficheiros de
  teste** do mesmo crate importam `server::{ControlPlane, Server}` sem gate: `sse.rs`,
  `http_server.rs`, `ipc_contra_o_daemon.rs`, `sse_reconnect.rs`. Total: **1 ficheiro de
  producao + 4 de teste**.

  IMPACTO. O crate do console nao compila em Windows, logo nada dele corre la: nem os
  testes, nem o binario. Isso toca duas coisas ja escritas no roadmap — o **G5**
  (determinismo Linux/Windows; o probe `scripts/determinism_probe.sh` existe e nunca correu
  em Windows) e o **D8 / H1** (empacotamento desktop com webview do SO).

  A RAIZ E O ADR-0014, NAO O `limits.rs` — e esta e a parte que nao pode ser arredondada.
  O `E0433` e um **sintoma de superficie**: o import cruza um `cfg` que nao devia cruzar.
  A causa a montante e a decisao de transporte do IPC — **UDS owner-only** (ADR-0014), que
  o Windows nao tem. Prova de que o sintoma nao e o problema: o gate esta em
  `led-daemon-bin`, e o proprio `led-daemon` **tambem nao serve** em Windows pela mesma
  razao. Fazer o `led-console-bin` compilar la produziria **um crate que compila e um
  console que nao fala com daemon nenhum**.

  CONSEQUENCIA PARA O G5 E O D8/H1: os dois **herdam uma decisao de arquitectura de
  transporte IPC**, nao um fix de import. Quem os abrir tem de decidir primeiro por onde
  o console fala com o daemon numa plataforma sem UDS — e isso e emenda ao ADR-0014, com
  o ADR-0026 §11-12 (limites **derivados**, nunca reescritos) como restricao a preservar.
  Planear o G5 ou o D8 a contar com um fix de uma linha aqui seria planear contra o facto.

  PROVA DE ALHEAMENTO ao PR #5 (tres factos independentes):

  1. `git blame`: a linha `:8` e de `4455a908` (2026-08-09) e a `:36` de `ffd82774`
     (2026-08-10). As duas nascem com a fundacao do `led-console-bin`, ha ~34 dias.
  2. `git log -1 -- crates/led-console-bin/src/limits.rs` = `ffd82774`. O ficheiro **nao e
     tocado** desde 2026-08-10; o PR #5 nao lhe mexeu numa linha.
  3. O changelog de 2026-08-10c ja registava o job Windows vermelho, e o de 2026-09-08
     nomeia esta causa por escrito. E defeito conhecido, nunca aberto como divida.

  EVIDENCIA PARA A CLASSIFICACAO — os dois lados, e o veredito no fim.

  Puxa para CIMA: o crate que nao compila e **o console**, que e exactamente o que o D8
  empacota; o G5 exige correr em Windows e nao consegue; e a divida esta silenciosa ha 34
  dias precisamente porque o job e `allow-failure` — um vermelho permanente ensina a nao
  olhar, e foi o que aconteceu.

  Puxa para BAIXO: o Windows e `continue-on-error` **por decisao de arquitectura**
  (`ci.yml:3-4`, ADR-0013: *«Windows e suporte e NAO orienta a arquitectura»*); nada hoje
  depende dele; e a raiz e o UDS do ADR-0014, portanto corrigir este E0433 **nao** daria um
  LUMYX funcional em Windows — daria um crate que compila.

  VEREDITO: **Medium** (decidido pelo responsavel em 2026-09-12, sobre esta evidencia).
  Nao `High` porque a **alcancabilidade nao se cumpre** — e o mesmo argumento que derrubou
  o `High` do TD-019, e aplica-lo aqui mantem a escala coerente. Nao `Low` porque o `Low`
  deste ledger e o TD-018, uma lacuna de `--help` mitigada pela mensagem de recusa; isto e
  uma plataforma inteira que nao compila, no caminho escrito do G5/D8. `Medium` e a forma
  do TD-017 e do TD-014: defeito real e nomeado, sem consumidor bloqueado hoje, que exige
  decisao **antes** do marco que depende dele.

  NENHUM FIX PROPOSTO, por instrucao. Registo so a restricao que qualquer correccao futura
  tera de respeitar, e que e o que a torna decisao e nao edicao: o ADR-0026 §11-12 exige que
  estes limites sejam **derivados** do daemon, *«nunca reescritos»* — o proprio gate
  `os_limites_sao_os_do_gs3_e_nao_copias` existe para impedir uma segunda copia. Qualquer
  saida tem de preservar isso.
  PRESERVADO pelo fix de 2026-11-23: nenhuma copia; o gate passou a comparar com
  `led_daemon_bin::limits::*` (o caminho que tambem compila em Windows), e a identidade
  com `server::*` e dada pelo `pub use`. Desvio do accept registado em
  ~/lumyx-evidence/2026-11-22-td021/accept.md.
# review_by retirado em 2026-11-23: era texto («antes de abrir trabalho no G5 ou no D8»), que
# num pending-verification o audit_gate trata como Critical. Nenhum prazo novo foi decidido,
# e nao se inventa uma data (precedente: TD-014).
```

---

## TD-022 — `o_daemon_recusa_a_linha_longa_por_si_proprio` faz `unwrap()` numa escrita que o daemon esta correcto em interromper

```yaml
td_id:     TD-022
title:     "O teste mede uma corrida entre a sua propria escrita de 64 KiB e o fecho do daemon; o `unwrap()` do `writeln!` transforma o comportamento DESEJADO da F1-B num vermelho intermitente do gate"
severity:  Medium
status:    closed
closed_on: 2026-09-26
closed_by: "3c60ab8 (correcao do lado do teste) + sonda Linux run 36245228354: o writeln! interrompido devolve BrokenPipe (errno 32) em Linux, 3/3 — o mesmo que em macOS. Conjunto aceite NAO alargado."
evidence_ref: docs/evidence/td-022-reverificacao-2026-10-08.md
required_test: o_daemon_recusa_a_linha_longa_por_si_proprio
source_files: crates/led-console-bin/tests/ipc_contra_o_daemon.rs
negative_control: |
  As tres falsificacoes do `falsification_required`, RE-EXECUTADAS em 2026-09-26 sobre
  57cf21d (3 execucoes cada, exit lido sem pipe, vermelhos de TESTE — 0 `error[E`):
  F1) interrupcao FORCADA + `unwrap()` cru reposto -> 101 x3, panico com BrokenPipe.
      Controlo F1c: a mesma interrupcao forcada com o codigo actual -> 0 x3 (verde).
  F2) o `writeln!` trocado por um erro ConnectionReset -> 101 x3: um erro nao-EPIPE
      continua a reprovar ("tolerar EPIPE" != "ignorar erros de escrita").
  F3) daemon mutado para NAO recusar a linha longa -> 101 x3, reprovado em `:206`.
      Achado: a resposta do daemon mutado AINDA traz `bad_request`; quem discrimina e a
      assercao "demasiado longa". A sonda tem o seu proprio controlo (fase 3 anulada ->
      INTERRUPCAO_NAO_OBSERVADA, vermelho).
origin:    "Primeira observacao 2026-08-13c (CLAUDE.md:629), segunda 2026-09-01 (CLAUDE.md:346), terceira 2026-09-22 com o panic capturado inteiro. Diagnosticado desde a primeira, NUNCA promovido a TD — por isso o audit_gate nunca o viu e foi redescoberto do zero tres vezes."
context: |
  MEDIDO HOJE, nao inferido. `scripts/baseline_watch.sh` (instrumento novo, escreve o
  output para ficheiro e le o `$?` sem pipe — KB-013) apanhou-o a primeira passagem:

      EXIT_CARGO=101
      thread 'o_daemon_recusa_a_linha_longa_por_si_proprio' (89574) panicked at
      crates/led-console-bin/tests/ipc_contra_o_daemon.rs:178:82:
      called `Result::unwrap()` on an `Err` value:
        Os { code: 32, kind: BrokenPipe, message: "Broken pipe" }
      test result: FAILED. 7 passed; 1 failed

  Prova preservada em /tmp/baseline_RED_20260922_140420.log (21321 bytes).

  LOCALIZACAO REAL: `ipc_contra_o_daemon.rs:178`. O changelog de 2026-08-13c diz `:177`
  — a citacao DERIVOU uma linha em cinco semanas. E o caso exacto que a lumyx-next-steps
  §2 avisa: `file:line` envelhece, reverificar antes de afirmar.

  CAUSA, lida no codigo dos dois lados:

  1. `led-daemon-bin/src/server.rs:264-274` — assim que `n > MAX_LINE` e a linha nao
     termina em `\n`, o daemon escreve a recusa (`:266`), faz `flush` (`:267`) e
     `break` (`:274`), FECHANDO sem drenar. O comentario in-loco explica porque:
     drenar e ler uma quantidade que o atacante escolhe, e prosseguir sem drenar
     deixaria o resto da linha gigante ser analisado como pedido novo. **Fechar e a
     decisao correcta da F1-B, e esta documentada como tal.**

  2. `ipc_contra_o_daemon.rs:178` — o teste ainda esta a escrever `MAX_BODY + 10` bytes
     quando esse fecho acontece, e o `writeln!(...).unwrap()` apanha EPIPE.

  O teste e o daemon estao numa corrida: quem chega primeiro ao fim da escrita. Sob
  carga (suite completa do workspace, 4 cores) o daemon ganha e o teste entra em panico.
  Isolado, o teste ganha — medido: 0 falhas em 54 execucoes apos um vermelho.

  O QUE O TESTE QUER PROVAR, lido do doc-comment `:164-166`: *«O daemon tambem recusa —
  a guarda do console nao e a unica defesa»*. Isso esta nas assercoes `:181-182`
  (`bad_request` + `demasiado longa`), e **essas nunca chegam a correr** quando o panic
  dispara. O `unwrap()` da linha 178 nao afirma nada sobre o daemon: afirma que a
  escrita do proprio teste coube antes do fecho, que e ruido de escalonador.
impact: |
  E um FALSO-VERMELHO, nunca um falso-verde: quando dispara, dispara alto, e nenhum
  defeito real fica escondido por ele. E isso que limita a severidade a Medium.

  O custo e outro e e de processo: `cargo test --workspace` e o gate de entrada de toda
  a missao neste repositorio, e um gate que falha 1-em-N e passa no rerun ensina a
  re-executar em vez de ler. No dia em que uma regressao a serio aparecer, o primeiro
  reflexo treinado sera correr outra vez. Ja aconteceu uma vez em 2026-09-01: duas
  falhas da suite foram reportadas como possivel regressao e a causa era carga.

  Custo medido nesta sessao: um turno inteiro gasto a re-diagnosticar do zero um defeito
  que ja estava escrito no CLAUDE.md, porque prosa de changelog nao tem `td_id` e o
  `scripts/audit_gate.py` so ve o ledger.
mitigation_now: |
  Nenhuma automatica. Na pratica, quem apanha o vermelho re-executa e passa — que e
  exactamente o habito que esta entrada existe para nomear como custo.
required_fix: |
  DO LADO DO TESTE, nunca do daemon. O daemon esta correcto e o ADR da F1-B fixa esse
  fecho como decisao; mexer em `server.rs` para acomodar um teste seria inverter a
  hierarquia (a lumyx-next-steps §3 regra 4 proibe).

  Tolerar EPIPE — e SO EPIPE — no `writeln!` da linha 178, mantendo intactas as duas
  asserçoes que provam a recusa. E seguro porque o daemon escreve a recusa e faz `flush`
  ANTES de fechar (`server.rs:266-267`), logo a resposta ja esta no buffer de recepcao
  do teste quando o EPIPE acontece: `read_line` continua a devolve-la.

  PROIBIDO: apagar as asserçoes `:181-182`; marcar o teste `#[ignore]`; tolerar qualquer
  `io::Error` em vez de so `BrokenPipe` (mascararia um erro de transporte a serio);
  drenar ou adiar o fecho no daemon.

  RISCO CONHECIDO E DELIBERADAMENTE NAO MITIGADO — a assercao fixa o errno.
  `assert_eq!(e.kind(), BrokenPipe)` afirma um valor que o kernel escolhe. Este
  repositorio ja mediu divergencia macOS/Linux desta classe exacta: 2026-08-17 (C0)
  encontrou o mesmo alvo a falhar no `connect` em Linux e no `send` em macOS, e o mesmo
  endereco a dar `PermissionDenied` numa plataforma e `BrokenPipe` na outra — e concluiu
  por escrito que *«nenhum teste pode afirmar o errno»*. A falsificacao determinista
  desta correcao correu SO em macOS.

  Alargar o conjunto aceite (p.ex. incluir `ConnectionReset`) foi CONSIDERADO E
  REJEITADO: seria escolher um errno que nao consigo observar — nao ha Linux nesta
  maquina (medido em 2026-08-13d: sem docker/colima/podman/lima/vagrant/multipass) — e
  acrescentaria um ramo que nenhum teste alcanca. Preferir o estrito: se o Linux
  divergir, a mensagem `:193` imprime `{e:?}` e NOMEIA o errno real. Falha ruidosa e
  diagnostica vale mais que tolerancia especulativa. E por isso que o status e
  `pending-verification` e nao `closed`.
pending_gate: |
  O job `test (ubuntu-latest)` verde num PR que contenha esta correcao, LIDO NO LOG e
  nao no simbolo de check — o precedente e a F7.2 (PR #4, 2026-09-08), onde o veredito
  vinculante foi a linha `test result` do log.

  O que o gate tem de decidir: se o `writeln!` interrompido em Linux devolve `BrokenPipe`
  (⇒ a correcao esta completa, promover a `closed` com este run como `evidence_ref`) ou
  outro errno (⇒ a mensagem de `:193` nomeia-o, e SO entao se decide o conjunto aceite,
  com o valor medido em vez de adivinhado).

  No log do ubuntu, distinguir panico em :190 (errno do writeln!) de reprovacao em :198
  (recusa ausente) — correccoes diferentes.
falsification_required: |
  Repor o `unwrap()` cru na escrita tem de reproduzir o vermelho com `BrokenPipe` sob
  carga de workspace. Controlo negativo obrigatorio: um erro de I/O que NAO seja EPIPE
  tem de continuar a reprovar — sem isso, "tolerar EPIPE" e "ignorar erros de escrita"
  ficam indistinguiveis, que e a forma do KB-012.

  E a asserçao de recusa tem de continuar a discriminar: um daemon que aceitasse a linha
  longa tem de reprovar em `:181`.
review_by: 2026-10-07
```

---

## TD-023 — Os gates de alocacao contam as alocacoes de todas as threads (led-hal, led-sequencer, audio-core, led-pixel-engine)

```yaml
td_id:     TD-023
title:     "Os gates `tests/no_alloc.rs` do led-hal, led-sequencer, audio-core e led-pixel-engine usam um contador GLOBAL: alocacoes do libtest noutras threads entram na janela e o gate reprova sem o caminho quente ter alocado"
severity:  Medium
status:    closed
closed_on: 2026-10-08
closed_by: "#42 (a98ff98, mergeado na main em edb4777, 2026-10-08): contagem por thread_local nos 5 gates + marca desligada ao fechar + teste deterministico outra_thread_marcada_nao_entra_na_contagem_desta. O #23 (697048a) NAO fechava: R6.1 mediu 10/500 em macos-26, 10/10 de OUTRA thread marcada (H3). Evidencia: CI da main edb4777 (run 37813416605, macOS e Ubuntu) + 5000 execucoes sob carga por SO (#43: 0/2500 + 0/2500)."
evidence_ref: docs/evidence/td-023-contador-por-thread-2026-10-08.md
origin:    "PR #8, run 36245590122 tentativa 2 (job macOS 108673138958, SHA 57cf21d, so docs): «calibrated hot path allocated 7 time(s) over 10000 frames». Mesma classe no led-sequencer: PR #20, run 37236057484, job 111535264226 (diff = so o ledger): «timeline render allocated 2 time(s) over 10000 frames» (180 vs 182). led-hal de novo no PR #17 (232 vs 237)."
required_test: outra_thread_marcada_nao_entra_na_contagem_desta
negative_control: |
  R7.2: contador antigo reposto (AtomicUsize global) -> o teste novo FAILED nos 5 binarios (local, copia de
  git archive a98ff98); sob carga (#43, contagem global + marca nunca desligada) as falhas voltam: 25/2500 em
  macos-26 e 1/2500 em ubuntu-24.04 (com a correcao: 0/2500 e 0/2500).
  R3.4 (mutacoes em copia, ~/lumyx-evidence/2026-10-05/r3.4/): `registar` sempre true (= contador global antigo) ->
  `ruido_de_fundo_noutra_thread_nao_reprova_o_hot_path` FAILED (led-hal :138); `registar` sempre false (contador cego) ->
  `o_contador_ainda_ve_o_que_e_alocado_na_thread_do_teste` FAILED (led-hal :155); led-sequencer alloc_zeroed cego,
  realloc cego e corpo vazio -> o teste dono FAILED em cada. Falsificador R3.4 ronda 2: NOT_FALSIFIED.
source_files: crates/audio-core/tests/no_alloc.rs, crates/led-hal/tests/no_alloc.rs, crates/led-pixel-engine/tests/no_alloc.rs, crates/led-sequencer/tests/no_alloc.rs, crates/led-protocols/tests/no_alloc.rs
context: |
  Os quatro ficheiros tinham `static ALLOCS: AtomicUsize` incrementado pelo alocador em
  QUALQUER thread (led-hal :10, led-sequencer :12, audio-core :13, led-pixel-engine :17 em
  79e52e2). `ALLOC_GATE` (led-hal :37, led-pixel-engine :44) so serializa os corpos dos testes
  do ficheiro; nao exclui as threads do libtest. O led-sequencer reprovou com UM so #[test] no
  binario: a contaminacao nao vem de testes vizinhos, logo nenhum Mutex a resolve.
  Consolida o TD-DRAFT-no-alloc-contador-global (2026-10-04), que nao entrou no ledger.
  O led-protocols ja atribui por thread desde a F7.2 (950a497) e e a referencia.
  Tambem com contador global (janela `MEDINDO`), sem flake observado, FORA deste TD por
  ordem do operador: led-daemon-bin/tests/custo_do_fanout.rs:69 e no_alloc_canal.rs:66.
  led-daemon-bin/tests/ipc_line_limit.rs mede memoria viva de OUTRA thread: nao e desta classe.
impact: |
  Falso-vermelho intermitente no job bloqueante `test (macos-latest)`. O contador antigo nao gera
  falso-verde: um contador que soma todas as threads nunca conta menos do que a thread do teste
  alocou. O contador por thread tem um limite proprio: ver LIMITE em required_fix.
mitigation_now: |
  [historico] re-run (1 por falha); desde 2026-10-07 regra D-REP (contagem por teste, flakes.log).
required_fix: |
  Atribuir por thread, como a F7.2 fez em crates/led-protocols/tests/no_alloc.rs
  (`E_A_THREAD_DO_TESTE`, `FORA_DA_THREAD`, janela `MEDINDO`), replicado nos quatro ficheiros
  (um #[global_allocator] nao se partilha entre binarios; nao ha crate de utilitarios de teste).
  Correcao no ramo fix/td-023-contador-por-thread (R3.4, 2026-10-05), mergeada pelo #23 (697048a, 2026-10-06).
  INSUFICIENTE (R6.1, H3: contador global + marca nunca desligada); corrigida pelo #42 (R7.2): contagem por
  thread_local nos 5 gates, incluindo o led-protocols.
  LIMITE (aceite, como na F7.2): o gate passa a provar «zero alocacoes NA THREAD QUE EXECUTA o
  caminho quente». Uma alocacao por frame delegada num worker persistente deixa de ser vista
  (falsificador R3.4, ataque b2: verde; com o contador global: «9921 time(s)»). Um spawn por
  frame continua a ser visto (o proprio spawn aloca na thread chamadora). Hoje nenhum caminho
  medido delega noutra thread: FORA_DA_THREAD = 0 em todas as janelas dos gates principais
  (medido em macOS; Linux = CI do PR).
  PROIBIDO: alargar a tolerancia, #[ignore], correr o teste isolado na CI.
falsification_required: |
  Por ficheiro: (1) `ruido_de_fundo_noutra_thread_nao_reprova_*` — thread de fundo a alocar
  em ciclo; a janela so fecha depois de >= 1000 alocacoes dela la dentro; exige contador
  global >= 1000 E por thread == 0. Mutar `registar` para devolver sempre true (= contador
  global) -> vermelho. (2) `o_contador_ainda_ve_o_que_e_alocado_na_thread_do_teste` (alloc,
  alloc_zeroed e realloc, uma assercao cada) — mutar para devolver sempre false -> vermelho.
  (3) Alocacao injetada no caminho quente -> vermelho.
  Ao fechar: o rename/remocao destes testes nao fica vermelho em nenhum gate (o e2e Inv3/C3 aceita
  0 testes; required_test exige linha estruturada que passou desde o R4.1 (#26), mas o audit_gate
  so o verifica com o TD `closed`) — fixar N
  por binario e os nomes completos na evidencia.
review_by: 2026-10-12
```

---

## TD-024 — `speed_factor_paces_playback` afirma um limite de relogio de parede

```yaml
td_id:     TD-024
title:     "`speed_factor_paces_playback` mede tempo de parede (<99 ms) que um runner partilhado pode exceder: falso-vermelho da classe do TD-006"
severity:  Medium
status:    open
origin:    "PR #8, run 36245590122 tentativa 1 (job macOS 108414070581, SHA 57cf21d, so docs): «10x must be faster than real time, got 99ms»."
required_test: speed_factor_paces_playback
source_files: crates/led-player/src/lib.rs
context: |
  crates/led-player/src/lib.rs:361-368 — `play(..., Speed::Factor(10.0))` (:365) medido com
  relogio real; assercoes `elapsed >= 8` (:367) e `elapsed < 99` (:368).
impact: |
  Falso-vermelho intermitente num job bloqueante; o que o teste quer provar (10x acelera)
  fica misturado com a latencia do SO.
mitigation_now: |
  Nenhuma; re-run.
required_fix: |
  Por decidir (nao implementar antes): tempo injetado (relogio logico, como o Pacer do
  daemon) ou afirmar as esperas calculadas em vez do tempo decorrido.
  PROIBIDO: alargar a tolerancia (subir o 99 ou baixar o 8), #[ignore], retry automatico.
falsification_required: |
  Speed::Factor(10.0) a comportar-se como 1x (mutacao) -> vermelho; com a correcao -> verde
  sob carga e sem depender do relogio real.
review_by: 2026-10-12
```

---

## TD-025 — O hook de pre-commit julgava o worktree, nao o indice

```yaml
td_id:     TD-025
title:     "O hook de pre-commit corria o debt gate sobre o WORKTREE: validava um estado que nao ia ser commitado, e nao via o commit que torna uma evidencia stale"
severity:  High
status:    closed
closed_on: 2026-10-01
closed_by: "eb791fe (correcao, PR #11) + 7ee2f89 (o teste passa a emitir «test_pre_commit_hook: N passed; M failed» dos contadores reais). Re-medido sobre 7ee2f89: 4 passed; 0 failed, exit 0."
evidence_ref: docs/evidence/td-025-hook-julga-o-indice-2026-10-07.md
required_test: test_pre_commit_hook
origin:    "Descrito na mensagem de eb791fe: D1 — o gate lia o ledger do worktree (indice 19 TD / worktree 20 -> «20 OK»); D2 — o stale usava git log <hash>..HEAD, cego as alteracoes em stage (o commit C4, 320ff94, passou o hook)."
source_files: scripts/pre-commit-hook.sh
context: |
  Ate 2026-10-01 estava pending-verification: a evidencia de 2026-09-29 so tinha a linha
  «cenarios: passou=N falhou=M», que o regex de scripts/audit_gate.py:84 nao aceita.
  Correcao: PR #11 (eb791fe), mergeado na main em 0f7857e (2026-09-29): o indice vira um commit
  candidato num worktree temporario e o gate corre la.
  Medido 2026-09-29 com tests/test_pre_commit_hook.sh em origin/main 445d296 (os dois ficheiros
  nao mudaram desde eb791fe):
    hook de origin/main: S1-S4 PASS, «cenarios: passou=4 falhou=0», exit 0
      (~/lumyx-evidence/2026-09-29/td025-hook-test-origin-main.txt)
  .git/hooks/pre-commit reinstalado a partir de scripts/pre-commit-hook.sh da main; igual byte a
  byte (sha256 f89f1fa9..., ~/lumyx-evidence/2026-09-29/pre-commit.origin-main).
  Hoje o gate so aceita evidencia no formato do `cargo test` («N passed; 0 failed» ou
  «test result: ok. N passed»).
negative_control: |
  O mesmo teste contra o hook antigo (57cf21d), re-medido sobre 7ee2f89: S1 FAIL, S2 FAIL,
  S3 FAIL, S4 PASS, «test_pre_commit_hook: 1 passed; 3 failed», exit 1. Com essa saida como
  unica evidencia (TD-025 closed num clone temporario) o audit_gate sai com exit 1:
  «CRITICAL TD-025: evidence_ref contains no 'N passed; 0 failed' line at all».
  Ambos em docs/evidence/td-025-hook-julga-o-indice-2026-10-01.md, secs. 2 e 3.
```

---

## TD-026 — O `audit_gate` ignora o returncode do `git log`: em clone raso o stale fica verde

```yaml
td_id:     TD-026
title:     "`files_changed_since` nao le o returncode do `git log`: num clone raso o hash da evidencia nao existe, o `git log` falha e o detector de stale devolve «nao mudou»"
severity:  High
status:    closed
closed_on: 2026-10-06
closed_by: "R4.1 (ramo ci/audit-gate-integridade): o stale passa a comparar o sha256 do CONTEUDO fixado na evidencia (linhas watched:) com o conteudo do workspace; o git deixa de ser usado. tests/test_audit_gate.py 34 passed; 0 failed. Apos 4 rondas do falsificador o required_test so conta dentro da REGIAO DE PROVA declarada na evidencia (--- prova --- / --- fim da prova ---): lista positiva, sem lista negra de formas NEG; pins duplicados/absolutos/com ../por symlink sao Critical."
evidence_ref: docs/evidence/td-026-028-audit-gate-conteudo-2026-10-06.md
required_test: test_r41_td026_clone_raso_igual_a_completo
origin:    "Encontrado em 2026-09-26 ao desenhar o job debt gate (PR #9)."
source_files: scripts/audit_gate.py, tests/test_audit_gate.py
context: |
  scripts/audit_gate.py:101-113 — `subprocess.run(['git','log','--oneline',
  f'{git_hash}..HEAD','--',p], capture_output=True)` (:107-108): so `stdout` e lido, o
  `returncode` nunca; `except Exception: pass` (:112) engole o resto.
  Medido 2026-09-29 num clone `--depth 1` de 84c146e: `git log --oneline e46151b..HEAD --
  crates/led-console-bin/tests/ipc_contra_o_daemon.rs` -> exit 128 («fatal: bad revision»);
  o gate sai 0 e da TD-022 `[OK]` sem ter podido verificar o stale.
  O job de CI contorna-o com `fetch-depth: 0` (PR #9); fora dessa configuracao o gate e fragil.
  CI, medido 2026-09-29: .github/workflows/ci.yml:134-136 — o job `debt-gate` faz
  `actions/checkout@v4` com `fetch-depth: 0` explicito. No log desse job na main 84c146e
  (run 36617074872): a entrada do checkout mostra `fetch-depth: 0`, o `git fetch` corre sem
  `--depth`, e nao ha nenhuma linha `fatal`/`bad revision`. O gate captura o stderr do `git log`
  (audit_gate.py:108), portanto uma falha dele nao apareceria nesse log.
impact: |
  Falso-verde do debt gate (a forma do KB-012) em qualquer checkout raso.
mitigation_now: |
  `fetch-depth: 0` no job `debt gate (audit_gate.py)` da CI.
required_fix: |
  Candidata, nao implementada: `git log` com returncode != 0 passa a Critical («nao
  verificavel»), nunca «nao mudou».
falsification_required: |
  Clone raso -> exit != 0 com «nao verificavel»; clone completo -> igual a hoje.
negative_control: |
  Os mesmos testes contra o audit_gate.py antigo (f318c97): test_r41_td026_clone_raso_igual_a_completo
  FAILED — num clone `--depth 1` o hash da evidencia nao existe, o `git log` falha calado e o gate
  antigo da verde com o ficheiro vigiado MUDADO. Com o gate novo o veredito do clone raso e igual
  ao do completo (stale). Ficheiro vigiado inexistente -> Critical «not verifiable». Evidencia, sec. 2.
review_by: 2026-10-12
```

---

## TD-027 — O `unsafe` do `audio-core` nao e exercido pelo Miri em nenhum gate versionado

```yaml
td_id:     TD-027
title:     "As 3 construcoes `unsafe` do `audio-core` (ring buffer SPSC) nao estao sob Miri na CI; a unica via e um script opt-in fora do repositorio"
severity:  Medium
status:    closed
closed_on: 2026-10-05
closed_by: "PR #17 (4a43167 + 035159f), mergeado na main em 7f1ec01: o job `miri (led-triple)` corre `ring_buffer::tests::` do audio-core sob o nightly pinado (6bdf43094) com piso N == 5. CI da main lida no log: run 37268736600 (7f1ec01) e run 37268800503 (79e52e2), 5 passed; 0 failed nas duas."
evidence_ref: docs/evidence/td-027-miri-ring-buffer-2026-12-06b.md
required_test: spsc_stress_no_loss_or_reorder_under_threads
origin:    "Lacuna de cobertura registada em 2026-09-20 (CLAUDE.md, contagem de unsafe) e confirmada em 2026-09-29."
source_files: crates/audio-core/src/ring_buffer.rs, .github/workflows/ci.yml
context: |
  crates/audio-core/src/ring_buffer.rs:24 (`unsafe impl Sync`), :55 e :75 (blocos `unsafe`).
  .github/workflows/ci.yml:202 — o job `miri` corre so `cargo +nightly-2026-06-02 miri test
  -p led-triple`. O `audio-core` so entra no laco do `~/lumyx-e2e.sh --miri` (linha 102),
  que e opt-in e nao versionado. Nenhum artefacto em docs/evidence/ regista uma execucao
  do Miri sobre o `audio-core`.
impact: |
  Uma regressao de memoria no ring buffer SPSC nao e apanhada por nenhum gate que corra
  sozinho.
mitigation_now: |
  Nenhuma automatica.
required_fix: |
  Por decidir: estender o job `miri` da CI ao `audio-core` (com a mesma exigencia N > 0) ou
  outra via versionada.
falsification_required: |
  Com o gate ligado: violar a disciplina SPSC do ring buffer (mutacao) -> Miri reporta UB e
  o job reprova; revertida -> verde com N > 0.
negative_control: |
  PR #22 [NEG-CTL] (fechado sem merge), headSha a29451a: `self.write.load(Ordering::Acquire)` ->
  `Ordering::Relaxed` em crates/audio-core/src/ring_buffer.rs. Run 37236379756, job 111536190663,
  mesmo toolchain pinado (rustc 1.98.0-nightly 6bdf43094): o passo do audio-core reprovou com
  «Undefined Behavior: Data race detected» em spsc_stress_no_loss_or_reorder_under_threads,
  exit 1, 0 `error[E` (vermelho do Miri, nao de compilacao). Excerto no evidence_ref, sec. 2.
review_by: 2026-10-12
```

---

## TD-028 — O detector de stale julga pelo commit no `git log`, nao pelo conteudo

```yaml
td_id:     TD-028
title:     "`files_changed_since` usa `git log <hash>..HEAD -- <ficheiro>`: um merge que nao muda o conteudo do ficheiro torna a evidencia «stale» (falso-vermelho)"
severity:  Medium
status:    closed
closed_on: 2026-10-06
closed_by: "R4.1 (ramo ci/audit-gate-integridade): o stale passa a comparar o sha256 do CONTEUDO fixado na evidencia (linhas watched:) com o conteudo do workspace; o git deixa de ser usado. tests/test_audit_gate.py 34 passed; 0 failed. Apos 4 rondas do falsificador o required_test so conta dentro da REGIAO DE PROVA declarada na evidencia (--- prova --- / --- fim da prova ---): lista positiva, sem lista negra de formas NEG; pins duplicados/absolutos/com ../por symlink sao Critical."
evidence_ref: docs/evidence/td-026-028-audit-gate-conteudo-2026-10-06.md
required_test: test_r41_td028_historia_sem_mudanca_de_conteudo_e_verde
origin:    "PR #7, run 36475926021 (job 109109510154, merge ref do PR): «TD-022: evidence is stale — source files changed after evidence was generated (hash 57cf21d): ['crates/led-console-bin/tests/ipc_contra_o_daemon.rs']», com o ficheiro inalterado."
source_files: scripts/audit_gate.py, tests/test_audit_gate.py
context: |
  scripts/audit_gate.py:101-113 (`files_changed_since`) decide por existencia de commits no
  `git log`, nao por diferenca de conteudo.
  Reproduzido em 2026-09-29 sobre a main 84c146e:
    git log --oneline 57cf21d..84c146e -- crates/led-console-bin/tests/ipc_contra_o_daemon.rs
      -> b86464b (merge do PR #6)
    git diff --quiet 57cf21d 84c146e -- (o mesmo ficheiro) -> exit 0 (conteudo igual)
  No PR #7 foi contornado com evidencia re-medida (docs/evidence/td-022-reverificacao-2026-09-28.md,
  git-hash e46151b); o gate nao foi alterado.
  O caso simetrico (conteudo mudado e depois revertido -> falso-verde?) nao foi medido.
impact: |
  Falso-vermelho do debt gate em merges que tocam a historia do ficheiro sem lhe mudar o
  conteudo; obriga a re-medir evidencia valida.
mitigation_now: |
  Re-medir a evidencia sobre um commit posterior (como no PR #7).
required_fix: |
  Por decidir; candidata: comparar conteudo (`git diff --quiet <hash> HEAD -- <ficheiros>`).
  Coordenar com o TD-026 (mesma funcao).
falsification_required: |
  Merge sem mudanca de conteudo -> OK; mudanca real no ficheiro -> Critical stale.
negative_control: |
  Os mesmos testes contra o audit_gate.py antigo (f318c97): test_r41_td028_historia_sem_mudanca_de_conteudo_e_verde
  FAILED — commits B (muda) e C (reverte) depois do hash da evidencia: o gate antigo ve-os no
  `git log` e da stale com o conteudo IGUAL. Simetrico: conteudo realmente mudado sem evidencia nova
  -> stale (test_r41_vigiado_alterado_sem_evidencia_nova_e_stale). Evidencia, sec. 2.
review_by: 2026-10-12
```

---

## TD-029 — O bloqueio de WiFi no Linux falha aberto em tres pontos, e nenhum teste distingue o resultado

```yaml
td_id:     TD-029
title:     "A guarda do ADR-0005 em Linux (`probe_linux`, led-hal/src/network_guard.rs:229) e o pre-voo do daemon deixam o show arrancar sem verificar o WiFi: operstate ilegivel ou nao-`up`, e qualquer `ProbeUnavailable`, contam como rede OK"
severity:  High
status:    closed
closed_on: 2026-12-04
closed_by: "PR #47 (R8.5c; head 449fb63, mergeado em 537da60, pais be329e5 + 449fb63). Fecho por ordem do proprietário (2026-12-04), N1, só documentação. Lido no log, job a job: (1) CI do #47 sobre 449fb63, run 47214066726, 9/9 success (windows 1144/0/10, ubuntu 1259/0/10, macOS 1263/0/10); (2) CI da main 537da60, run 47218852126, 9/9 success, os mesmos números; (3) medição no Linux, PR #77 (draft, não mergear), run 47113213543 sobre 79dd1b2, 11/11 batem com o esperado. Verifier ronda 7 PASS (bc32781); falsificador rondas 8–8d; accept v3 + adendas 1–3. Tudo com sha256 no evidence_ref."
origin:    "ROADMAP 0.8 (candidato) e plano consolidado 0.H; recon e falsificacao (agente separado) a 2026-10-04, por leitura do codigo — nao executado em Linux real. Severidade High decidida pelo operador: guarda de seguranca fail-open."
source_files: crates/led-hal/src/network_guard.rs, crates/led-daemon-bin/src/preflight.rs, crates/led-daemon-bin/src/run.rs
context: |
  Tres pontos, todos medidos no codigo:
  (1) `probe_linux` (:260) — `if let Ok(state) = fs::read_to_string(&operstate_path)`: uma interface sem fio cujo
      operstate nao se le e IGNORADA; o resultado final e `Ok(())`, "sem WiFi".
  (2) `probe_linux` (:261) — so bloqueia `state == "up"`. [INFERIDO, doc do kernel citada de memoria, por confirmar]
      `dormant` (L1 activo a espera de 802.1X/WPA) e `unknown` (que o kernel manda tratar como capaz de dados)
      tambem passam como "sem WiFi".
  (3) `preflight.rs:151-156` — `Err(ProbeUnavailable)` → `network_ok: true` ("prosseguindo com aviso"). Por isso o
      ramo que ja existe para `/sys/class/net` ausente ou `read_dir` falhado (network_guard.rs:234-244) tambem deixa
      o show arrancar; e uma correccao que so devolva `ProbeUnavailable` em (1) NAO bloquearia nada.
  E o journal escreve `network_checked: sem WiFi ativo` (preflight.rs:141) no caso (1) — afirma que verificou.
  Cobertura: `rg probe_linux crates/` devolve so a definicao (:229) e a chamada (:128). O ramo Linux e EXECUTADO no
  job ubuntu por `led-hal/src/hal.rs:234` (`hal_with_guard_wifi_block_does_not_panic`), que aceita qualquer resultado
  — executado sem oraculo. A decisao de rede do pre-voo e testada so com guarda FALSA (`GuardaFalsa`, alvo
  192.168.2.156); o `WifiBlockGuard` real nunca e chamado pelo pre-voo em teste (os E2E usam loopback e saem em
  `todos_loopback()`, preflight.rs:120). E o teste `sonda_indisponivel_prossegue_mas_nunca_afirma_ter_verificado`
  (preflight.rs:462-471) FIXA o defeito (3): afirma `ProbeUnavailable` → `network_ok true`.
  Drift doc/codigo: network_guard.rs:107 diz `/sys/class/net/wl*/operstate`; o codigo deteta por `wireless/` ou
  `phy80211/` (:251-252).
impact: |
  Um show em Linux pode arrancar sobre WiFi activo — o que o ADR-0005 proibe (jitter de 31 ms medido na bancada de
  2026-07-20) — com o journal a dizer que a rede foi verificada. Nao observado em Linux real.
mitigation_now: |
  Nenhuma automatica. Em macOS o pre-voo usa `probe_macos`. [2026-10-07] Desde o R4.T o ponto (3) so se aplica a
  plataformas NAO suportadas (D1); os fail-open por interface (Linux operstate/flatten, macOS ifconfig) continuam.
required_fix: |
  Decisao do operador (toca a politica do ADR-0005 e area protegida): fail-closed no PRE-VOO, nao so na sonda —
  `ProbeUnavailable` com alvo de rede → `network_ok: false` com mensagem explicita; override so por flag explicita,
  registada no journal. Na sonda: operstate ilegivel → `ProbeFailed` [2026-10-07: D1 — `ProbeUnavailable` passou a
  significar SO nao suportado e NAO bloqueia; usa-lo aqui reabria o fail-open]; estados nao-`down` de uma interface sem
  fio (pelo menos `up`, `dormant`, `unknown`) → tratados como activos, a confirmar na doc do kernel. A decisao da sonda
  extraida para uma funcao pura sobre uma raiz injectavel (`probe_linux_em(raiz: &Path)`). O teste
  preflight.rs:462 tem de ser INVERTIDO (nao apagado) na mesma fatia, com o porque no commit. Accept aprovado antes.
falsification_required: |
  Sonda, com sysfs falso em tempdir: wlan0 `up`, `dormant`, `unknown` → activo; `down` → inactivo; sem `wireless/` →
  ignorada; operstate ilegivel → ProbeFailed [D1, 2026-10-07] (reprova com o codigo actual). Pre-voo, com alvo NAO-loopback e
  guarda injectada: ProbeUnavailable → network_ok false (reprova com o codigo actual, preflight.rs:156); com a flag de
  override → true e a linha no journal. Os dois a correr no job ubuntu, com N_executado == N_esperado.
progress: |
  2026-10-07 (fix/td-029-sonda-falhada-bloqueia, accept R5 aprovado — opcao B). FEITO: o ponto (3) para
  plataformas SUPORTADAS (numa nao suportada continua nao-fatal, de proposito: D1) e o ramo
  `/sys/class/net` ausente/`read_dir` falhado. Variante nova `ProbeFailed { probe, error }` (Display CRITICAL);
  Linux :252/:260 e macOS :164/:170 (linhas em 2926a3a) devolvem-na; `ProbeUnavailable` fica SO para SO nao suportado (D1, zero
  docs/adr/). Pre-voo: ProbeFailed → network_ok false + `network_probe_failed`; com `--assume-no-wifi` (so CLI,
  por execucao) → true + `network_assumed_by_operator` em CADA pre-voo; flag com sonda OK → `network_override_unused`;
  WifiActive bloqueia sempre. O teste preflight.rs:462 foi PRESERVADO para ProbeUnavailable e INVERTIDO para
  ProbeFailed (`sonda_falhada_numa_plataforma_suportada_bloqueia`).
  ACHADO D4 (observabilidade): o caminho IPC do `load` (run.rs, `apply_ipc`) PERDIA TODAS as notices do pre-voo —
  nenhuma chegava ao journal, nao so as de rede. Passa a escreve-las com o mesmo `notice_to_json` do caminho CLI,
  zero campos novos (e2e `dois_loads_ipc_com_override_deixam_dois_eventos_no_journal`).
  POR FAZER (mantem o TD aberto): pontos (1) operstate ilegivel ignorado e (2) `dormant`/`unknown` como inactivos,
  e a extraccao `probe_linux_em(raiz)` — fora do accept R5. Nao executado em Linux real.
  RESIDUAIS medidos pelo falsificador (R4.T, ~/lumyx-evidence/2026-10-07/r4.T/falsifier.md):
  (a) os 4 sitios D3 (macOS :164/:170, Linux :252/:260) devolvem ProbeFailed mas NENHUM teste o exercita — repor
      `ProbeUnavailable` ou `Ok(())` ali deixa a suite verde (MA2/MA3). Fecha so com sondas injectaveis
      (`probe_macos_com`/`probe_linux_em`) — alteracao do led-hal fora do accept.
  (b) O equivalente macOS do ponto (1): se o `ifconfig <if>` falhar, `is_interface_active_macos` devolve `false` e a
      interface Wi-Fi conta como INACTIVA; o pre-voo regista `network_checked`. Medido sem mutacao (FI_E). Fail-open.
  (c) Observabilidade: no arranque com IPC (`run_with_control_com`) o Arm/Play do show inicial descarta os eventos
      (`let _ = rt.apply(..)`): o journal nao mostra `transitioned` para ready/playing nesse caminho.
  (d) [por leitura, nao executado] Linux: `entries.flatten()` ignora em silencio entradas de `/sys/class/net` com erro
      de I/O. macOS: `networksetup` com exit 0 mas sem bloco Wi-Fi reconhecivel conta como «sem WiFi». Mesma classe do
      ponto (1): fail-open dentro da sonda. O mesmo efeito por outra via (falsificador ronda 4, MR7): um embrulho no
      led-daemon-bin que converta `ProbeFailed` em `ProbeUnavailable` antes do pre-voo — nenhum teste o ve, porque a
      sonda real nunca falha nos testes. Escopo: apesar do titulo «Linux», (b) e (d) sao macOS.
  (e) Limites dos testes (falsificador ronda 2): remover um #[test] so e apanhado pela contagem N (o cargo da exit 0);
      o teste de ambiente procura padroes textuais so no src/ do led-daemon-bin (um meio que nao use `std::env`/`var(`,
      ou uma leitura do ambiente noutro crate que alimente `Config`, escapa-lhe — MB1d, ronda 3); os oraculos temporais
      observam uma janela finita (40 ticks) depois do arranque. O teste da guarda REAL no binario reconhece a
      permissiva pelo NOME e, num runner sem WiFi, envia frames por software para 192.0.2.10 (TEST-NET); a sua
      asserção «sem a flag nao ha override» (MR4/MR5) so discrimina onde a guarda real nao reprova por WiFi (CI sem
      WiFi, ou com falha injectada) — numa maquina com WiFi activo e cega a esse mutante. No caminho IPC o fio e
      medido (status `frames == 0` depois de um load recusado); no modo CLI nao (MCLI4, NOT_MEASURED: UDP para o IP
      do proprio en0 e descartado nesta maquina, sem recetor que sirva de oraculo). A ORDEM das notices face aos
      eventos no journal nao e afirmada (MC8b, ronda 8: o D4 fala de formato, nao de ordem). O `esc()` do journal nao
      escapa `\n`: um erro de sonda com quebra de linha parte o JSONL nos dois caminhos (anterior ao TD-029).
  (f) RESOLVIDO (R5.2, decisao do operador 2026-10-07): D2(a) = aviso em stderr E evento JSONL em CADA pre-voo que use
      o override. O aviso sai no `preflight`, guardado por `DecisaoRede.override_usado`; cobertura ESTRUTURAL (capturar o
      stderr real exigiria fazer a sonda falhar no binario, e hooks de injecao no binario estao proibidos).
  FRONTEIRA (R5.2, aprovada pelo operador): toda a politica D1–D3 vive na funcao pura `preflight::decidir_rede`
  (resultado da sonda × flag → network_ok, notices, override_usado). Prova: tabela EXAUSTIVA (4 resultados × 2 flags,
  exaustividade forcada em compilacao) + teste ESTRUTURAL (1 so chamada de `decidir_rede`, 1 so `.check()` no src de
  producao, `NetworkPolicyError` so interpretado dentro da funcao). Controlo negativo: WiFi+flag aceite, segundo
  decisor no run.rs e aviso removido → os tres vermelhos.
  RONDA 10 (falsificador, contra a fronteira): FALSE_GREEN com 12 sobreviventes DENTRO (tabela com 1 payload por variante;
  estrutural textual contornavel por alias/espaco/comentario; aviso stderr so verificado como texto). Fechados por
  CLASSE, sem hooks: (i) `decidir_rede_e_invariante_ao_payload` (varios payloads reais por variante; a decisao e a da
  tabela e os detalhes nomeiam o que a sonda disse); (ii) `o_efeito_no_cli_e_no_ipc_e_o_que_decidir_rede_decide`
  (e2e por tabela: 8 resultados × 2 flags, nos caminhos CLI e IPC, arma sse decidir_rede(..).network_ok — apanha um
  2.o decisor seja qual for a grafia); (iii) o estrutural tira comentarios ANTES do corte, conta o identificador em
  qualquer forma e sem espacos, e recusa alias do enum; (iv) `o_aviso_sai_em_stderr_em_cada_pre_voo_com_override`
  re-executa o proprio binario de teste e conta o aviso no stderr real (2 pre-voos → 2 avisos). Os 12 reaplicados:
  vermelhos. Ronda 11 NAO aberta (ordem do operador).
  FORA da fronteira (ronda 9/10, declarado): MF9 (wrapper run_with_control a ligar o override sem show — so
  discriminavel com injecao no binario, proibida; o e2e por tabela cobre run_com/run_with_control_com, nao os
  wrappers que escolhem a guarda real) e o fio IPC/D4 (MW9a–d, MC9: subscritores em loads recusados, eventos depois
  do show_loaded, campo novo na resposta com sonda OK, codigo de recusa novo, serializador sem escape de `\`).
  RONDA 11 (2026-10-08, 060f232): FALSE_GREEN, 9 sobreviventes DENTRO (N1–N9: decisao pelo texto do erro, pelo nome
  da guarda, por `wlx*`, pelo texto de «SO nao suportado»; 2.o decisor em preflight()/apply_ipc/UFCS; aviso no stdout).
  R7.1 (decisao do operador: PROVA POR TIPOS, NAO POR TEXTO): `preflight::politica_rede` — entrada de `decidir_rede`
  so `Sonda` (enum sem campos) × `wifi_ativo: bool` × `assume_no_wifi: bool`; `classificar` reduz o resultado da
  guarda a isso descartando o payload; `DecisaoRede` com campos privados e sem construtor publico; os textos vao para
  o journal por `notices_da_rede`, que so le a decisao; `Preflight` (modulo `relatorio`) com campos privados, o
  `network_ok` com fio so vem de uma `DecisaoRede`. Testes: tabela exaustiva 3×2×2=12; payloads e nomes de guarda
  REAIS (pre-voo 12×3×2 e e2e CLI+IPC 8×2, com o esperado escrito a mao); dois `load` no mesmo daemon com a guarda a
  mudar entre eles (nas duas ordens); stderr e stdout em pipes separados. O estrutural fica como reforco.
  LIMITE (stop condition do R7.1, reportado): o `network_ok` acaba em `led_daemon::PreflightReport` (campos `pub`,
  `all_clear()` publico; congelado na GS1.6/ADR-0023) — quem tem um `PreflightReport` em maos pode altera-lo antes
  do `Arm`. Fechar isso por tipos exige mudar a API do led-daemon: decisao do operador.
  RONDA 12 (2026-10-08, 23eab37): N1–N9 todos mortos (N1T/N2T/N3T/N9T e N4T/N8T nao compilam). FALSE_GREEN com 6
  sobreviventes DENTRO, nenhum via PreflightReport.
  DECISAO DO OPERADOR (R8.2, 2026-10-08): o #32 entra como CORRECAO DE SEGURANCA (a main tem hoje o fail-open:
  ProbeFailed prosseguia); o TD-029 CONTINUA OPEN. RESIDUAIS DECLARADOS:
  - NV1: no ramo `supports_discovery:false`, `Preflight::sem_fio_a_proteger` (network_ok=true sem DecisaoRede)
    substitui `com_rede` depois de uma decisao que bloqueou — a fechar no R8.5;
  - NV2: `preflight()` ainda ve o texto do erro (`medido`) e pode decidir por ele — a fechar no R8.5;
  - NV3: com >1 alvo (o rig real tem 5) + SondaFalhou, `sem_fio_a_proteger` — os testes usam 1 alvo — R8.5;
  - NV4: `notices_da_rede` recebe o nome da guarda e pode omitir `network_override_unused` (o journal mente) — R8.5;
  - NV7: o aviso em stderr pode sair vazio com >1 alvo (o estrutural aceita `eprintln!` vazio) — R8.5;
  - NV10: `preflight_e_registar` pode refazer `preflight(.., assume_no_wifi=true)` sem a flag (override fabricado;
    2 consultas a guarda que o contador textual nao ve) — R8.5;
  - NV8 (e N7 na mesma classe): escrever `network_ok` num `PreflightReport` antes do `Arm` — ACEITE pelo operador
    (ADR-0023 congelado; N7 apanhado por `cada_load_decide_com_o_resultado_da_sua_propria_sonda`);
  - MF9 (wrappers que escolhem a guarda real) e o fio IPC/D4 (MW9a–d, MC9) — fora da fronteira, como nas rondas 9/10.
  R8.5 (reforco aprovado pelo operador, ramo fix/td-029-reforco a partir da main 93cfc26):
  - NV1/NV3: «sem fio a proteger» e uma ENTRADA do decisor (`Fio::{SemSaida, SoLoopback, Rede}`); o
    `Preflight` tem UM construtor (`novo`), que exige uma `DecisaoRede` — `sem_fio_a_proteger` deixou de existir;
  - NV10: o override e um TOKEN (`AssumeNoWifi`, sem campos publicos) cujo unico construtor
    (`da_linha_de_comando`) e chamado so pelo parser da CLI; `Config.assume_no_wifi: Option<AssumeNoWifi>`;
    `decidir_rede` e `preflight` recebem `Option<&AssumeNoWifi>`;
  - NV2: `medicao::medir` consulta a guarda e devolve a entrada do decisor + um `Detalhe` OPACO (campos privados);
    o `preflight()` ja nao ve o texto do erro (o `NetworkPolicyError` deixou de ser importado no modulo);
  - NV4: as CHAVES do journal sao funcao so do `Veredito` (`Veredito::chaves`); o `Detalhe` so escreve o texto;
  - NV7: o aviso D2(a) verificado COMPLETO no stderr do filho com o rig de 5 alvos;
  - NV8: NAO alterado (ADR-0023); teste estrutural — um so literal `PreflightReport {..}` no crate (em
    `Preflight::novo`), zero `all_clear`, zero escritas em `.network_ok`.
  Fixtures = o rig real: 5 alvos de rede, discovery ligado/desligado, presenca toda/um calado/um nao sondavel,
  13 payloads reais × 3 nomes de guarda × override → journal verificado linha a linha em 468 pre-voos; e2e com
  5 alvos (6200 px) nos caminhos CLI e IPC. Tabela exaustiva 3×4×2×2 = 48.
  R8.5b (#47, 8b99cef; decisões (a)/(b) do operador): por interface, Ativa/Desligada/Indeterminada; indeterminado =
  sonda falhada (bloqueia; o override permite; nunca desbloqueia WiFi ativo); WiFi = QUALQUER de wireless/, phy80211/,
  DEVTYPE=wlan, prefixo wl. Ronda 14: FALSE_GREEN — 9 DENTRO, todos lacunas de TESTE (P2, L2–L6, H13, H14b, H11; Linux
  medido na CI ubuntu-24.04 pelo #48, fechado sem merge).
  R8.5c (#47; accept v2 aprovado pelo operador, sha 527329b8…67ee): um teste nomeado por sobrevivente (veredito no
  led-hal + frase do journal pela tabela FRASES no led-daemon-bin); sondas por parâmetro (probe_macos_com,
  classificar_entradas); estruturais de probe_linux/probe_wifi/RAIZ_SYSFS; teste no /sys real do runner Linux; só
  diretórios são interfaces (`bonding_masters`). Residual declarado: rádio sem nenhum dos 4 sinais (TD-DRAFT
  2026-10-09, item da checklist de certificação física). Fecho SÓ com a ronda do falsificador limpa e por ordem.
  R8.5c v3 (accept v3 sha 03e620dd…4472 + adenda 1 sha 1f155136…9d55, aprovados pelo proprietário a 2026-11-28): o #47
  passa a levar o R8.5c (não o R8.5b). Correção por classe do FALSE_GREEN do falsificador R8.5c e das 6 rondas do
  verifier: adaptadores macOS «comando + função pura» com fixtures reais (incl. en0 com o WiFi desligado, capturado
  pelo proprietário), mapeamento do read_dir, estruturais por AST (syn/quote só dev-deps), guarda real sem cfg(test)
  em tests/wifi_guard_real.rs (também com ambiente limpo). Merge da main be329e5 (8874fc9); código de teste com o cfg
  da sua plataforma, e o clippy de Windows -D warnings como detetor (aacce43). Falta: verifier ronda 7, falsificador,
  ledger-keeper, medição Linux e a CI do #47 lida job a job.
  LIMITE DECLARADO, classe (b) — sabotagem deliberada (R6-Th: desligar a guarda pelo nome da thread; R6-Um: detetar a
  marca do processo-filho): nenhum teste corrido pelo cargo a exclui por princípio. Mitigação: review_required. O teste
  do BINÁRIO entregue (fora do cargo, ambiente limpo, contra o oráculo) é um TD-DRAFT com accept próprio, depois do #47.
  Falsificador R8.5c v3 (só testes; produção intocada). Ronda 8 (bc32781): FALSE_GREEN S1a/S1b, um networksetup morto por
  sinal lido como sucesso → 5533229 (teste de sinal nos 2 adaptadores). Ronda 8b (5533229): FALSE_GREEN G1 (com
  --assume-no-wifi o daemon usaria a PermissiveGuard) e S1e (exit ≥ 2 tomado por sucesso) → d02da2b: tabela sobre
  guarda_para (192 casos), o binário real também com a flag, e r85c_s1_tabela_de_exits_falha_fechada_em_cada_adaptador
  (exits {1,2,4,5,10,127,255} + sinal 9). LIMITE DECLARADO, ponto único: cada mutante S1 cai por 1–2 testes; apagar a
  tabela de exits reabre a classe (mudança de teste, fora da classe (a)). No fecho: required_test =
  r85c_s1_tabela_de_exits_falha_fechada_em_cada_adaptador.
  Ronda 8c (f37f063; a 1.ª corrida, interrompida pelo limite de uso a 2026-11-28, não conta; repetida a 2026-11-29):
  FALSE_GREEN, 5 DENTRO da classe G1 em run.rs — G1L/G1F (guarda_para decide pelo conteúdo do output: loopback, 1.º
  alvo) e G1M/G1A/G1I (run_with_control escolhe a PermissiveGuard sem show inicial, sem autoplay ou sem integridade).
  FRONTEIRA MUDADA pelo proprietário (accept v3 adenda 2, sha 5e0ffe22…4f13): a classe G1 passa a prova ESTRUTURAL, no
  molde do probe_wifi — teste syn sobre run.rs: (a) as guardas só nascem no guarda_para; (b) guarda_para fixado por
  igualdade estrutural; (c) os 2 chamadores exatamente `let guard = guarda_para(cfg);` + `&*guard`. A tabela do
  guarda_para ganha rigs só loopback e mistos nas 2 ordens (576 casos). run.rs entra nos source_files. Só testes.
  Ronda 8d (abe35b8, 2026-11-29): FALSE_GREEN, 4 DENTRO (K8–K11: o pré-voo é saltado, filtrando a saída do palco antes
  do preflight; a guarda não é trocada). Fechos anteriores todos vermelhos. DECISÃO A do proprietário (accept v3 adenda
  3, sha 46e17512…598e): o ciclo de mutações PARA (critério de paragem: DENTRO em 4 rondas seguidas) e o R8.5c entra no
  #47; K8–K11 → TD-040 (correção no ponto de efeito, accept próprio, depois do #47). Verifier dispensado sobre o commit
  final (docstring + ledger); a ronda 7 foi sobre bc32781.
fix_ref:   "R8.5c no #47 (accept v3 sha 03e620dd…4472 + adendas 1–3), integrado em 537da60. Código de produção e testes como descritos em progress (R8.5c v3, rondas 8–8d)."
evidence_ref: docs/evidence/td-029-fecho-2026-12-04.md
required_test: r85c_s1_tabela_de_exits_falha_fechada_em_cada_adaptador
negative_control: |
  Controlo negativo do required_test (R8.5c, ~/lumyx-evidence/2026-11-28-td029/impl/5-8b/negctl.out), em cópias com
  `cargo clean` + touch por variante e binários distintos (KB-015): S1e_portas (`unwrap_or(1) == 1`) e S1j_ifconfig
  (`unwrap_or(1) != 1`) ficam vermelhos SÓ pela tabela de exits; S1a/S1b (portas e ifconfig) pela tabela de exits +
  teste de sinal; todos por `panicked at`, 0 `error[E`; C0 e C0 reposto verdes. audit_gate sobre um fecho sintético
  (ronda 8c rep. §5.2): rename/remoção do teste no código → exit 1 (stale); rename com sha e prova regenerados → exit 1.
  Os fechos Linux do R8.5c (L1–L6) vermelhos em ubuntu-24.04 na medição #77. Evidência: evidence_ref §1–§4.
limits_declared: |
  Ver evidence_ref §5. (i) Classe (b), sabotagem deliberada (R6-Th, R6-Um): mitigação review_required, que com o fecho
  continua viva no review_required do TD-040 (os mesmos 3 ficheiros + ADR-0005). (ii) TD-040 (K8–K11): o pré-voo pode
  ser saltado filtrando a saída antes do preflight — aberto, High, verde em macOS e Linux. (iii) Ponto único: apagar a
  tabela de exits reabre S1e/S1j no gate cargo; mitigação = este required_test + watched. (iv) Rádio sem nenhum dos 4
  sinais: TD-DRAFT 2026-10-09. (v) Hardware: nenhum show arrancado num Linux real com WiFi ativo — NOT_MEASURED.
  (vi) Fora do âmbito (era o pré-voo do daemon): o lumyx-hwcheck e o led-player abrem saída sem guarda — TD-041.
review_required: "Mudanças a crates/led-hal/src/network_guard.rs exigem revisão do proprietário antes do merge (limite da classe (b), accept R8.5c v3 §4). Declarado, não imposto por ferramenta: sem CODEOWNERS (decisão do proprietário, 2026-11-28: o autor não aprova o próprio PR e a main tem enforce_admins). Desde o fecho (2026-12-04) é o review_required do TD-040 que o mantém."
review_by: 2026-12-12
```

---

## TD-030 — O detetor de coerência do TD-002 disparou em arm64 (macos-26): «coherence violated 1 times»

```yaml
td_id:     TD-030
title:     "audioshare_scalars_beat_timestamp_coherent_under_concurrency (o detetor do TD-002, closed) reprovou uma vez no runner macos-26-arm64: uma snapshot de AudioShare::scalars() com beat e timestamp_ms incoerentes"
severity:  Critical
severity_note: "Critical por decisão do operador (ordem F, 2026-10-11): a reprodução confirmou incoerência real e pior — scalars() devolve o snapshot de OUTRA instância de AudioShare. (Provisória High desde 2026-10-07.)"
status:    closed
closed_on: 2026-11-26
closed_by: "Decisao do proprietario (2026-11-26): aceitou o resultado da medicao de fecho N=3000 (PR #65 [MEDICAO], fechado sem merge; run 45738144174, jobs 139636283990, 139636284296, 139636284481, lidos no log pela API) e o caminho de fecho. F = fix/td-030-seqlock @ 7aeec49 (PR #56): 0/3000 violacoes em ubuntu-24.04 x86_64, macos-26 arm64 e ubuntu-24.04-arm aarch64, com 12 testes em 3000 iteracoes nas tres. Regra de saida do accept da medicao: manter o seqlock. Fecha COM DESVIOS ao criterio do accept v3 (ver desvios_fecho): o criterio v3 NAO foi cumprido."
evidence_ref: docs/evidence/td-030-fecho-2026-11-27.md
required_test: audioshare_scalars_beat_timestamp_coherent_under_concurrency
origin:    "PR #30 (R4.6, so a etiqueta da imagem macOS mudou), run 37585504571, job 112674573237 `test (macos-26)`, Image macos-26-arm64 20260907.0351.1 (a mesma do macos-latest): `panicked at crates/led-pixel-engine/src/reactive.rs:474:9: coherence violated 1 times: beat/timestamp_ms from different publishes`. Nao repetido (STOP, 2026-10-07). Unica ocorrencia conhecida; o teste passou em todas as runs anteriores lidas."
source_files: crates/led-pixel-engine/src/reactive.rs, crates/led-pixel-engine/src/seqlock.rs, crates/led-pixel-engine/tests/td030_estrutural.rs, crates/led-pixel-engine/tests/no_alloc_reativo.rs
context: |
  Leitura (R5.1 passo A, origin/main bc7991f) — NENHUMA das hipoteses de defeito no codigo se confirma:
  H4 um so `load()` por `scalars()` (reactive.rs:101-103, `*self.scalars.load().as_ref()`);
  H5 todos os escalares publicados numa so struct (`publish`, :81-91; o `spectrum` esta num RwLock a parte e nao entra
     em `scalars()`);
  H6 o reader do teste usa UMA snapshot por verificacao (:460-466);
  H2 o estado inicial (ts=0, beat=false) esta excluido por `timestamp_ms > 0`.
  O fecho do TD-002 (2026-06-19) foi verificado so em x86_64 (macOS Intel local); o Miri correu so o subset simples.
  arc-swap 1.9.1 (Cargo.lock). Hipoteses abertas: ordenacao de memoria em arm64 (no arc-swap ou na leitura da struct
  pelo Guard), ou um defeito do proprio teste que a leitura nao viu.
impact: |
  Se for real: em arm64 (Apple Silicon, Raspberry Pi 5, nos ARM) o render pode ler beat e timestamp de publishes
  diferentes — o defeito exato que o TD-002 fechou em x86. O rig de producao e x86/Linux hoje; o macOS de autoria e arm64.
required_fix_v2: |
  Accept v2 (operador, ordem F; sha 714e43cc…87e4): latch de sequencia proprio sem unsafe (src/seqlock.rs), um so
  escritor por estrutura, leitor limitado a K tentativas com fallback no ultimo snapshot valido desta instancia
  (contado), loom + Miri, teste novo audioshare_isolamento_entre_instancias (vermelho antes: 13/500 isolado, x86_64)
  e o teste original inalterado. Fecho: 0 violacoes em x86_64 E arm64 com N registado, nas condicoes intercaladas da
  medicao; fecha so por ordem do operador.
required_fix_v3: |
  Accept v3 (sha d62a24c8119b9afd848a80458aa1c01c394e3389cac711c797247e194198caa6; v2 arquivada, sha 714e43cc…87e4):
  o latch passa a UM incremento por publicacao (o escritor escreve o slot que os leitores nao leem e so depois
  avanca a sequencia; o leitor nao muda), mais 9 oraculos: modelo sequencial com as duas paridades, frescura e
  monotonia, fallback sob contencao forcada, ids unicos, TENTATIVAS_DO_LEITOR == 16, scalars() nao espera pelos
  locks, Escritor nao Clone/Copy, estruturais por AST no fecho de chamadas, no_alloc_reativo com todas as seccoes.
  Ronda 2 (accept-r2, sha 29be6621…441c, aprovado com adenda sha f310f138…0879 a 2026-10-22): Leitor::ler devolve
  Result<_, Esgotado> com as tentativas contadas (API privada do crate) e os oraculos O1, O2, O2-bis, O3 (loom),
  O4 (lista de permitidos) e O5 (fallback sem alocacao). Commits 4374ba7, 3df0325, 4938316, 7aaea37.
  Fecho: como no v2, e ainda G5 sem sobreviventes DENTRO e DR-6 (loom + Miri do seqlock) como check obrigatorio
  na CI. Fecha so por ordem do operador.
cronologia: |
  FACTO: o commit f7530f0 (correcao por classe, protocolo de um incremento) foi criado a 2026-10-15 12:07 CEST.
  O accept v3 foi aprovado pelo operador a 2026-10-21 ~00:07 CEST (DECISOES-2026-10-20.md, DR-1 (a)). O codigo
  precedeu a aprovacao em 5 dias; a 2026-10-15 a mudanca de protocolo estava por confirmar (HANDOFF-ordemG.md).
  A aprovacao posterior nao e autorizacao retroativa: fica registado como desvio.
  FACTO: os commits da ronda 2 (2026-10-22 11:59–14:49 CEST) sao posteriores a aprovacao do accept-r2
  (2026-10-22 08:08 CEST) e tocam so nos 3 ficheiros que a adenda autorizou.
  FACTO: push do ramo para origin/fix/td-030-seqlock a 2026-11-12 12:49:40 -03:00 (reflog local). O operador
  confirmou a 2026-11-15 que o autorizou (DECISOES-2026-11-15.md); nao ha registo escrito anterior a essa data.
estado_ronda: |
  Ronda 2 NAO passa. G5-r2 (2026-10-28): FALSE_GREEN, 9 sobreviventes DENTRO (N1, N2, N3, N4, N5, N6, N8, N10,
  N11), relatorio sha 7514991a…2ddb. Verifier 2026-11-12 em 7aaea37 (x86_64): gates de codigo verdes, veredito FAIL
  por este ledger descrever o v2. Falsifier 2026-11-12: FALSE_GREEN, 11 sobrevivem a todos os oraculos e 7 so o loom
  apanha; o loom nao corre na CI. Ronda 3: so em rascunho, nao aprovada (accept-r3-RASCUNHO.md sha 01262c79…fc11 e
  a v2 de 2026-11-14 sha 7919be6a…418c). Medicao de fecho N=3000 e arm64: NOT_MEASURED em 7aaea37.
required_fix: |
  Medir primeiro (R5.1 passo B: o teste em ciclo, N=500, macos-26 arm64 · ubuntu-24.04 x86 · ubuntu-24.04-arm). Se a
  taxa > 0 em arm64 e 0 em x86 → incoerencia real → accept da correcao (contrato canonico + hot-path = area protegida)
  antes de tocar no codigo. Se 0 em todas → registar a taxa e decidir (flake raro vs defeito raro).
measured: |
  R5.1 passo B (PR #34 [MEDICAO], fechado sem merge; run 37679978773): o teste ISOLADO, binario compilado uma vez,
  N=500 por runner, premissa 1 teste/iteracao: macos-26 arm64 0/500 · ubuntu-24.04-arm aarch64 0/500 ·
  ubuntu-24.04 x86_64 0/500 (0 vacuas). Taxa isolada < ~0,6 % em todas — nao reproduz. A ocorrencia unica foi no
  workspace inteiro sob carga. Nao ha base para Critical nem para fechar; proposta: medicao com carga, ou D-REP
  (a 2.a ocorrencia em qualquer lado → STOP).
  R6.2 (PR #40 [MEDICAO], fechado sem merge; run 37735914766, d9754d6, 2026-10-08): o teste N=500 por runner COM
  binarios de teste do workspace a correr em paralelo, carga amostrada por iteracao: macos-26 arm64 0/500 (sob carga
  498) · ubuntu-24.04-arm aarch64 0/500 (500) · ubuntu-24.04 x86_64 0/500 (499); 0 vacuas; carga viva no fim.
  Limite: nenhuma volta completa da suite dentro da janela. (A 1.a tentativa, run 37735572443, 0/1500, nao conta:
  carga sem prova.)
  ESTADO: EM OBSERVACAO (operador, R7.3, 2026-10-08) — sem mais medicao as cegas. D-REP: a 2.a ocorrencia em
  qualquer job → STOP com os valores que o diagnostico do PR #39 imprime na falha (beat, timestamp_ms, beat
  esperado, ultimo publish concluido, iteracao do reader).
  2.a OCORRENCIA (2026-10-11, PR #49, job test (macos-26)) → STOP D-REP → diagnostico (ordem E, PR #50 [MEDICAO]):
  isolado 0/7000 em todas as arquiteturas; com os outros testes de AudioShare do binario em paralelo: macOS x86_64
  local 14/3000 (ArcSwap) contra 0/3000 (controlo std::RwLock), macos-26 arm64 2/300; ubuntu x86_64/aarch64 0/300.
  As marcas por campo mostram snapshots de OUTRA instancia (sr=48000 de outro teste), internamente coerentes.
  Reproducao minima SO com arc-swap 1.9.1, sem codigo LUMYX (ordem F 1a, PR #52 [MEDICAO], N=1000 intercalado com o
  led-pixel-engine): macos-26 arm64 29/1000 (producao 14/1000); ubuntu-24.04 x86_64 0/1000; ubuntu-24.04-arm 0/1000;
  macOS x86_64 local: ver a evidencia de fecho. → a causa esta no arc-swap 1.9.1 (estrategia por omissao), nao no uso
  do LUMYX; levantamento: o AudioShare.scalars e o UNICO uso de arc-swap no workspace.
  FECHO N=3000 (D7, opcao B; PR #65 [MEDICAO], fechado sem merge; run 45738144174, 2026-11-26): F = seqlock @ 7aeec49,
  C = ArcSwap @ 28be05e, intercalados, 12 testes de reactive::adversarial_tests em 3000 iteracoes por arquitetura.
  F: 0/3000 em ubuntu-24.04 x86_64, macos-26 arm64 e ubuntu-24.04-arm aarch64 (outros=[] nas tres).
  C: 0/3000 em x86_64 e aarch64; 68/3000 em macos-26 arm64 (coerencia_original=1, isolamento=67).
negative_control: |
  NEG-1 — o controlo C da mesma medicao (run 45738144174, job 139636284296, macos-26 arm64): o ArcSwap pre-correcao
  (28be05e), intercalado com F no mesmo runner, da 68/3000 iteracoes com violacao (coerencia_original=1,
  isolamento=67), onde F da 0/3000. Em x86_64 e aarch64 Linux C da 0/3000: so o macos-26 arm64 discrimina.
  NEG-2 — mutacoes do protocolo do seqlock apanhadas pelo loom: M01, M02, M03, M05, M06, M07, M09. Na CI sobre
  7aeec49 (run 44972169387, job 137054117026 `loom (TD-030 seqlock)`): «TD-030 gate: OK — std 14 oraculos, loom
  2/2, 7 canarios mortos», cada um por panico de assercao em seqlock.rs:238/239 (e :265/266), 0 `error[E`.
  Localmente (falsifier 2026-11-12, 7aaea37, seqlock.rs byte-identico): as sete com pkg exit=0 e loom exit=101.
  Excertos no evidence_ref, sec. 3.
desvios_fecho: |
  Desvios ao criterio de fecho do accept v3, aprovados pelo proprietario a 2026-11-26. O criterio v3 (G5 sem
  sobreviventes DENTRO e DR-6 como check obrigatorio) NAO foi cumprido.
  (a) Sobreviventes que ficam como divida de forca dos testes: M04 (w-slots-release-sem-fence; provavelmente
  equivalente, a confirmar) e S02, S03, S04 — evasões deliberadas ao oráculo estrutural O4; o reforço desse oráculo é decisão pendente.
  (b) DR-6 incompleto: o loom corre na CI mas nao e check obrigatorio da main; o Miri do seqlock nao esta na CI.
  Detalhe no evidence_ref, sec. 4.
review_by: 2026-11-30
```

---

## TD-031 — Os testes constroem `Config` do led-daemon-bin campo a campo: um campo novo toca 7 ficheiros de teste em 2 crates

```yaml
td_id:     TD-031
title:     "Os testes constroem `led_daemon_bin::Config` com literal campo a campo; um campo novo obriga a editar 7 ficheiros de teste em 2 crates"
severity:  Low
status:    open
origin:    "R8.5 (#44, 2026-10-08): `assume_no_wifi: bool` → `Option<AssumeNoWifi>` tocou run.rs + 5 ficheiros de teste em led-daemon-bin (e2e_output, end_to_end, refresh_rate, profile_validation, sonda_de_rede) e 2 em led-console-bin (http_server, ipc_contra_o_daemon). O ipc_contra_o_daemon.rs é vigiado pelo TD-022 → a evidência do TD-022 ficou stale e teve de ser regenerada (c883875, e367b90). Registado por decisão do operador (F1b, 2026-10-09), a partir do TD-DRAFT do F1."
source_files: crates/led-daemon-bin/src/run.rs
context: |
  `Config` é `pub`, com campos `pub` e `impl Default` (run.rs). Os testes repetem o literal inteiro em vez de
  `Config { campo_relevante, ..Default::default() }`. No F0 isto apareceu como acoplamento: run.rs entrou na
  lista de ficheiros QUENTES (D1) por causa disto, e um campo novo propaga-se a ficheiros vigiados por evidência.
impact: |
  Só custo de mudança e risco de evidência stale; nenhum comportamento errado.
mitigation_now: |
  Nenhuma. run.rs está na lista quente do Parallel Gauntlet (um só escritor).
required_fix: |
  Nos testes, usar `..Default::default()` (ou um builder de teste) e escrever só os campos que o teste exercita.
  PROIBIDO: mudar o `Default` de produção para acomodar testes (o Default é contrato: integridade NotVerified,
  override None, sem saída). Tocar em ipc_contra_o_daemon.rs volta a deixar o TD-022 stale: regenerar a
  evidência no mesmo PR.
falsification_required: |
  Acrescentar a `Config` um campo novo com Default → `cargo test --workspace` compila sem editar nenhum teste.
  Hoje falha em 7 ficheiros.
review_by: 2026-11-30
```

---

## TD-032 — A precedência «ausente vence indeterminado» da presença (RT-003) não tem teste: invertê-la passa verde

```yaml
td_id:     TD-032
title:     "Nenhum teste combina um controlador CALADO com um que NÃO se consegue sondar: inverter a precedência da presença (indeterminado vence ausente) deixa o gate verde e o show arma com um nó em falta"
severity:  Medium
status:    open
origin:    "Falsificador ronda 13 do TD-029 (2026-10-08, X7, FORA do TD-029): a mutação «indeterminado vence ausente» em `presenca_de_todos` deixou o workspace 107/1186/0/9 e clippy 0; o oráculo do falsificador (um nó calado + um não sondável) reprovou. Registado por decisão do operador (R8.5b, item 4)."
source_files: crates/led-daemon-bin/src/preflight.rs
context: |
  O código ATUAL está certo: `presenca_de_todos` (preflight.rs, `let agregado = match (ausentes_totais.is_empty(), indeterminado)`)
  faz o ausente vencer o indeterminado — a hierarquia do `Veredito` do lumyx-hwcheck. O que falta é o TESTE: os casos
  de presença do rig real (o_rig_real_de_5_alvos_journal_linha_a_linha) têm «todos», «um calado» e «um não sondável»
  separados, nunca juntos. É a combinação que decide a precedência.
impact: |
  Sem consequência hoje. Uma regressão nesta linha passaria a CI e, com um nó calado e outro sem rota, o pré-voo daria
  devices_present=true com `devices_unverified` — o show arma e um nó fica escuro (exatamente o RT-003, palco escuro).
  Medium e não High: exige uma regressão; não é um defeito ativo.
required_fix: |
  Teste de tabela em preflight.rs com combinações de 5 alvos: {calado, não sondável, presente} em todas as
  composições de pelo menos um calado e um não sondável → `devices_missing` e devices_present=false; o nó calado é
  nomeado. Só teste; nenhuma mudança de produção.
falsification_required: |
  A mutação X7 (trocar `(false, _) => Missing` pela precedência inversa) tem de ficar vermelha.
review_by: 2026-11-30
```

---

## TD-033 — `beatflash_render_latency_under_1ms` é um orçamento de tempo de parede num teste unitário

```yaml
td_id:     TD-033
title:     "beatflash_render_latency_under_1ms afirma `elapsed < 5 ms` ao relógio de parede, dentro do binário de testes partilhado: falha sob carga sem defeito no render"
severity:  Medium
status:    open
origin:    "Diagnóstico do TD-030 (ordem E, 2026-10-11, x86_64 local i5-8210Y, debug), contado nos ficheiros por iteração: suite completa 1/300; filtro reactive::adversarial_tests 1/1000; controlo std::RwLock 2/1000; intercalado ArcSwap 2/2000 e RwLock 7/2000. Total: 13 falhas em 6300 execuções, sempre com outros testes em paralelo. Registado por decisão do operador (ordem F, item 3)."
source_files: crates/led-pixel-engine/src/reactive.rs
context: |
  `led-pixel-engine::reactive::adversarial_tests::beatflash_render_latency_under_1ms`: 1000 píxeis, um render,
  `assert!(elapsed.as_millis() < 5)`. O nome diz 1 ms e o limite é 5 ms. Corre em paralelo com os outros testes do
  binário, por isso o tempo medido inclui preempção e carga alheias. É a classe do TD-006 e do TD-024 (orçamento de
  tempo de parede num teste partilhado).
impact: |
  Falsos vermelhos sob carga (CI ou local) que custam reruns e escondem sinais reais. Não prova a propriedade de
  tempo real: um verde com a máquina ociosa não diz nada do pior caso.
required_fix: |
  Mover o orçamento para um gate de performance separado (processo próprio, plataforma declarada, N execuções e
  percentil registados), como o TD-006 fez com `#[ignore]` + execução manual ou um job dedicado. No teste unitário fica
  só o que é determinístico. Nesta ordem o teste NÃO é alterado.
falsification_required: |
  Com a suite completa em paralelo e N fixo, o teste unitário deixa de depender do relógio (0 asserts de tempo de
  parede no binário partilhado). O gate de performance reprova um render com uma espera plantada.
review_by: 2026-11-30
```

## TD-034 — Dois testes UDP sobre loopback assumem que o SO entrega tudo: falharam no ubuntu-24.04 (causa provável: buffer de receção, não medida)

```yaml
td_id:     TD-034
title:     "artnet_sequence_is_per_universe_and_wraps_skipping_zero e same_seed_same_wire_drop_count tratam a perda de datagramas pelo SO como defeito do código (o primeiro) ou como perda injetada (o segundo)"
severity:  Medium
status:    closed
closed_on: 2026-11-21
closed_by: "PR #57 (2267dbd), mergeado na main em 4692ae2: leitura em lotes com diagnóstico (recebidos/esperados, última sequência, primeira em falta) no teste do artnet; no udp_chaos, a pré-condição «o proxy leu os 200» separada da divergência de `dropped`. CI do #57 lida no log, por job: run 44160888889, tentativas 1–5, job test (ubuntu-24.04) 134314074716, 134356324435, 134358308070, 135579832822, 136867257680 — udp_chaos 5 passed; 0 failed e led_protocols lib 82 passed; 0 failed nas cinco."
evidence_ref: docs/evidence/td-034-udp-loopback-2026-11-21.md
required_test: artnet_sequence_is_per_universe_and_wraps_skipping_zero
origin:    "CI do PR #56 (fix/td-030-seqlock), job test (ubuntu-24.04). Run 43769313651/1 (63876ed, job 132981430242): os dois testes falham no mesmo job. Run 43769394091/1 (807949c, job 132981687706): falha só o do artnet; tentativa 2 (job 134261764965) verde. Registado em ~/lumyx-evidence/flakes.log: artnet 2 ocorrências (D-REP STOP), same_seed_same_wire_drop_count 1."
source_files: crates/led-protocols/src/artnet.rs, integration-tests/tests/udp_chaos.rs, integration-tests/src/lib.rs
context: |
  (1) `led-protocols::artnet::tests::artnet_sequence_is_per_universe_and_wraps_skipping_zero` envia 300 datagramas
  ArtDmx seguidos para um socket loopback e só depois lê 300 com `recv_from(..).unwrap()` e `read_timeout` de 500 ms
  (`loopback_pair`, artnet.rs:537-538). As duas falhas são iguais: `Os { code: 11, kind: WouldBlock }` em
  artnet.rs:577:49, ou seja, esgotou o timeout sem o datagrama seguinte.
  (2) `integration-tests::udp_chaos::same_seed_same_wire_drop_count` envia 200 datagramas através do
  `UdpChaosProxy` (40 % de perda, seed 99) duas vezes e compara `proxy.dropped()`: falhou com left 69, right 86
  (udp_chaos.rs:132:5).
  Causa (INFERÊNCIA, não medida no runner): o buffer de receção do socket (SO_RCVBUF por omissão do kernel) não
  comporta uma rajada de 300 datagramas de ~530 bytes enviada antes de qualquer leitura. O kernel descarta o
  excedente sem erro, e o teste lê menos do que enviou. No (1) isso aparece como WouldBlock no `unwrap()`. No (2) o
  proxy recebe menos datagramas numa das execuções, a sequência do PRNG avança por um número diferente de entradas e
  o total de `dropped` diverge, embora a perda injetada seja determinística por datagrama recebido. O teste não
  distingue as duas origens de perda. Não é defeito do `ArtNetDevice` nem do proxy: o macOS-26 passou nos dois runs.
  INFERÊNCIA: no Linux, um SO_RCVBUF pedido acima de `net.core.rmem_max` é limitado a esse teto sem devolver erro;
  aumentar o buffer não garante, por si, que a rajada cabe num runner cujo teto desconhecemos.
impact: |
  Falsos vermelhos no job obrigatório test (ubuntu-24.04), que bloqueiam o merge e custam reruns. Pior: um rerun
  verde esconde que o (1) afirma «a sequência envolve 1..=255» sobre dados que podem ter chegado incompletos, e que o
  (2) mede ruído do SO como se fosse determinismo do caos. O `unwrap()` não diz quantos chegaram nem em que
  sequência parou, por isso a falha não se distingue de uma regressão real.
required_fix: |
  (1) Primeira via: leitor concorrente. O receptor arranca numa thread ANTES da rajada e drena enquanto o emissor
  envia; alternativa equivalente: enviar em lotes e drenar cada lote antes do seguinte. O teste continua a EXIGIR
  os 300 datagramas e a sequência completa 1..=255 com envolvimento: nenhuma perda é tolerada.
  (2) Trocar o `unwrap()` do `recv_from` por uma falha com diagnóstico: recebidos N de 300, última sequência vista,
  primeira sequência em falta.
  (3) No `same_seed_same_wire_drop_count`, separar as perdas do SO das perdas injetadas: o proxy conta o que
  recebeu além do que descartou, a entrada é drenada de forma concorrente como em (1), e a asserção de determinismo
  compara as perdas injetadas para a mesma sequência de entradas. Se o proxy não recebeu os 200, isso é falha de
  pré-condição do teste, com o número, e não divergência de determinismo.
  (4) Só se a primeira via não chegar: dimensionar SO_RCVBUF com `socket2` como dev-dependency (já no Cargo.lock
  como transitiva, versão 0.6.4), lendo o tamanho efetivo concedido e falhando cedo, com o valor, se for
  insuficiente. `libc` com `unsafe` está rejeitado.
falsification_required: |
  Controlo negativo: enviar 299 em vez de 300, e, noutra mutação, saltar uma sequência no emissor. Nos dois casos o
  teste do artnet tem de reprovar com a mensagem de diagnóstico (recebidos/esperados, última sequência, primeira em
  falta) e NÃO com pânico de `unwrap()`. No teste do chaos, entregar ao proxy 199 em vez de 200 tem de reprovar como
  falha de pré-condição com o número recebido, e não como divergência de `dropped`. Reverter as mutações devolve o
  verde. Corrido em ubuntu-24.04 (onde falhou) e em macos-26, com `uname -m` na região de prova.
negative_control: |
  Três PR [NEG-CTL] (fechados sem merge), um por mutação, cada um com um só commit sobre 4692ae2 e sem tocar no
  ci.yml. Lidos job a job pela API (/actions/jobs/<id>/logs); arquitetura = Runner Image do «Set up job» + triplo do
  toolchain no passo de instalação do Rust. Os dois jobs com rustc 1.100.0 (0ef1bc386 2026-11-09). Excerto no
  evidence_ref, sec. 2; logs em ~/lumyx-evidence/2026-11-21-td034-controlos-negativos/ci-negctl/ (SHA256SUMS).
  N1-299 — PR #58, e6b59e5, `enviar_em_lotes(&dev, &rx, 299)`. Run 44958338412: job 137011339746 (ubuntu-24.04,
  x86_64-unknown-linux-gnu) e job 137011339571 (macos-26-arm64, aarch64-apple-darwin), nos dois
  «test artnet::tests::artnet_sequence_is_per_universe_and_wraps_skipping_zero ... FAILED» — «recebidos 299 de 300;
  última sequência vista Some(44); primeira em falta: índice 299 (esperada 45, vista None)»; 81 passed; 1 failed.
  N2-salto — PR #59, 89c9397, o emissor salta a sequência 101. Run 44958356888: job 137011395815 (ubuntu-24.04,
  x86_64-unknown-linux-gnu) e job 137011395779 (macos-26-arm64, aarch64-apple-darwin), nos dois o mesmo teste
  FAILED — «recebidos 300 de 300; ... primeira em falta: índice 100 (esperada 101, vista Some(102))»; 81 passed; 1 failed.
  N3-199 — PR #60, badfcf9, o último lote chega ao proxy com n - 1. Run 44958376005: job 137011454533 (ubuntu-24.04,
  x86_64-unknown-linux-gnu) e job 137011454564 (macos-26-arm64, aarch64-apple-darwin), nos dois
  «test same_seed_same_wire_drop_count ... FAILED» — «pré-condição: o proxy leu 199 de 200 datagramas (seed 99)»;
  4 passed; 1 failed. No job macOS falhou também o detetor do TD-030 (reactive.rs:488), fora da mutação.
  Nos seis: mensagem de diagnóstico, nunca pânico de unwrap(); 0 `error[E`. Repostos (base 4692ae2, run 44160888889),
  os dois testes passam.
review_by: 2026-12-15
```

---

## TD-035 — `ShowSigner::generate()` usa o getrandom, mas quatro maneiras acidentais de enfraquecer a semente passam os testes

```yaml
td_id:     TD-035
title:     "Os testes de generate() (led-show-recorder/src/signing.rs) não apanham E1–E4: semente parcial (128 bits), fallback ao relógio, erro do getrandom engolido e semente sobrescrita depois do fill; e o teste estrutural tem um falso vermelho (F1)"
severity:  Medium
status:    open
origin:    "Gauntlet N3 da correção B do TD-021 (ciclo6, 2026-11-24/25): ronda 3 do falsifier, dentro do modelo de ameaça escrito no accept (regressões ACIDENTAIS). Cada fuga foi confirmada por mutação executada, com os 15 testes do crate verdes. Logs do operador: ~/lumyx-evidence/2026-11-22-td021/ciclo6/falsifier-r3/E*.log e F1.log. O CIO escolheu o commit com dívida (opção 3); a correção entrou no PR #63 (6ce4ade)."
source_files: crates/led-show-recorder/src/signing.rs
context: |
  A correção do TD-021 trocou /dev/urandom por `getrandom::fill(&mut seed)?` e acrescentou três testes:
  `from_seed_depende_de_cada_byte_da_semente`, `getrandom_usa_o_backend_por_omissao` e
  `generate_usa_getrandom_e_nao_ha_cfg_em_producao` (estrutural). Nenhum deles mede o que sai do getrandom
  para dentro da semente. Fugas confirmadas:
    E1 `getrandom::fill(&mut seed[..16])?` — só 128 bits da semente vêm do SO.
    E2 `if getrandom::fill(&mut seed).is_err() { seed[..16] = <relógio> }` — fallback ao relógio.
    E3 `let _ = getrandom::fill(&mut seed);` — erro engolido; a semente fica a zeros em silêncio.
    E4 `getrandom::fill(&mut seed)?` seguido de `seed[..16]` sobrescrito com o relógio.
    F1 (falso vermelho) `use getrandom::fill;` + `fill(&mut seed)?` reprova o teste estrutural, embora correto.
  Fora do modelo (revisão do PR + security-guardian, não testes): generate() falso sob cfg(test), corpo em
  comentário, módulo local ou alias com o nome getrandom.
impact: |
  Sem consequência hoje: o código atual está certo. Uma regressão destas passaria a CI e produziria chaves de
  assinatura previsíveis — E3 com o getrandom a falhar dá sempre a mesma chave —, o que anula a garantia do
  ADR-0004 (autenticidade do show assinado). Medium e não High: exige uma regressão; não é defeito ativo.
required_fix: |
  Separar a origem da entropia do resto de generate(): uma função interna que recebe a fonte (o getrandom em
  produção, uma fonte de teste nos testes) e devolve a semente inteira ou o erro. Testes de comportamento sobre
  ela: (a) os 32 bytes vêm todos da fonte (E1, E4); (b) uma fonte que falha devolve Err e nunca uma chave (E2, E3).
  O teste estrutural passa a aceitar `fill` importado (F1). Assinatura pública de generate() inalterada.
falsification_required: |
  As mutações E1, E2, E3 e E4 têm de ficar vermelhas, e a F1 verde. A M1 (semente a zeros) e a M2 (volta o
  /dev/urandom) do TD-021 continuam vermelhas.
review_by: 2026-12-31
```

---

## TD-036 — `custo_do_fanout` afirma uma razão de tempo de parede num teste da CI: reprovou no macos-26 sem mudança de código

```yaml
td_id:     TD-036
title:     "o_custo_do_fanout_e_medido_e_nao_cresce_superlinearmente (led-daemon-bin) asserta razao_sem <= 8.0 sobre tempos de parede no binário de testes da CI: 9.20× no test (macos-26), verde na repetição"
severity:  Medium
status:    closed
closed_on: 2026-11-26
closed_by: "PR #66 (671daa8, mergeado em b4c3b7a). pending_gate cumprido e lido no log, job a job: test (ubuntu-24.04) e test (macos-26) do PR (run 45874287754, jobs 140097324488/140097324368) e do push na main (run 45874977001 tentativa 1, jobs 140099654455/140099654632) — nos 4, «o_custo_do_fanout_e_medido_e_as_alocacoes_sao_exactas ... ok» e «o_custo_do_fanout_em_tempo_nao_cresce_superlinearmente ... ignored». O windows (allow-failure) da main falhou na tentativa 1 por outro teste (TD-038) e passou na 2; o critério 8/8 da main foi substituído por decisão do proprietário (2026-11-26). Fecho por ordem do operador."
evidence_ref: docs/evidence/td-036-custo-do-fanout-2026-11-26.md
required_test: o_custo_do_fanout_e_medido_e_as_alocacoes_sao_exactas
negative_control: |
  Locais, sobre cópia (macOS arm64, ~/lumyx-evidence/2026-11-26-td-fanout/): (A) gate de tempo com LIMITE plantado
  a 1.0 → «o_custo_do_fanout_em_tempo_nao_cresce_superlinearmente ... FAILED», «5 alvos custaram 4.04× um alvo …
  acima do limite de 1×», exit 101 (04-neg-a-tempo); (B) assert de alocação 5.0 → 4.0 →
  «o_custo_do_fanout_e_medido_e_as_alocacoes_sao_exactas ... FAILED», left 5.0 right 4.0, exit 101 (05-neg-b-aloc).
  Repostos, os dois voltam ao verde. Excertos na secção 2 do evidence_ref.
fix_ref:   "branch fix/td-035-fanout-tempo (2026-11-26): o veredito de tempo sai do teste da CI para um gate de performance manual `#[ignore]` no mesmo ficheiro (o_custo_do_fanout_em_tempo_nao_cresce_superlinearmente), no molde do TD-006; os asserts de alocação ficam iguais, no teste renomeado o_custo_do_fanout_e_medido_e_as_alocacoes_sao_exactas. Os dois serializados por um Mutex (SERIE), como o ALLOC_GATE do led-hal."
pending_gate: |
  CI do PR desta branch lida job a job: test (macos-26) e test (ubuntu-24.04) com
  «o_custo_do_fanout_e_medido_e_as_alocacoes_sao_exactas ... ok» e
  «o_custo_do_fanout_em_tempo_nao_cresce_superlinearmente ... ignored». Fecha por ordem do operador.
review_by: 2026-12-15
related:   TD-006 (mesma classe: orçamento de tempo de parede num teste partilhado; resolvido com #[ignore] + execução manual), TD-024, TD-033
origin:    "Ocorrência 1: run 45810176438/1, job 139875657757 `test (macos-26)` (macos-26-arm64), commit 453db9b, PR #56: «5 alvos custaram 9.20× um alvo (sem calibração), acima do limite de 8×» (custo_do_fanout.rs:257). Tentativa 2 (job 139880075073) verde. Registada em ~/lumyx-evidence/flakes.log (1.ª ocorrência, 1 repetição) e no TD-DRAFT ~/lumyx-evidence/2026-11-26-td030-fecho/TD-DRAFT-custo-do-fanout-tempo-de-parede.md."
source_files: crates/led-daemon-bin/tests/custo_do_fanout.rs
context: |
  O teste mede 1 e 5 alvos, com e sem calibração, e assertava a razão 5:1 de ns/frame (mínimo de 5 rondas) <= 8×.
  O próprio comentário registava 5.20× medido localmente e que um limite colado ao medido «reprova por carga da
  máquina». O custo_do_fanout.rs não mudou entre 7aeec49 e 453db9b. NÃO medido: se os 9.20× foram carga do runner
  ou desvio real.
impact: |
  Falsos vermelhos no job obrigatório test (macos-26), que custam reruns; com o D-REP, a 2.ª ocorrência é STOP.
  Os asserts de alocação (exatos, sem ruído) são a parte do teste que tem de ficar na CI.
required_fix: |
  Tirar o assert de tempo do binário da CI para um gate de performance próprio (#[ignore] + execução manual, como o
  TD-006); os asserts de alocação ficam iguais.
falsification_required: |
  O gate de tempo ainda sabe reprovar (LIMITE plantado a 1.0 → panicked); o de alocação também (5.0 → 4.0 →
  panicked). O teste da CI corre com o de tempo em `ignored`. Evidência em ~/lumyx-evidence/2026-11-26-td-fanout/.
```

---

## TD-037 — O audit_gate não deteta td_id duplicados: dois TD-035 entraram na árvore com «0 Critical»

```yaml
td_id:     TD-037
title:     "scripts/audit_gate.py não verifica a unicidade do td_id: o merge 8e64f68 (origin/main com o #64 em fix/td-035-fanout-tempo) deixou dois blocos td_id TD-035 no ledger e o pre-commit deu 34 entries, 0 Critical"
severity:  Medium
status:    closed
closed_on: 2026-11-27
closed_by: "PR #67 (7191494). pending_gate cumprido e lido no log, job a job (run 45986300010; leitura em ~/lumyx-evidence/2026-11-26-td037/ci-7191494/, TABELA.txt + SHA256SUMS): gate suite (audit_gate + hook), job 140462685770 — «test test_td_id_duplicado_e_critical ... ok», «test test_td_id_distintos_nao_disparam_a_regra ... ok», «test_audit_gate: 36 passed; 0 failed» e «gate-suite: exit 0 · 36 passed · 0 failed · esperados 36» (36 = N_GATE); debt gate (audit_gate.py), job 140462685726 — «Result: 0 Critical, 0 Warning, 23 OK · 11 open · 2 wontfix». Os 8 jobs do run em success. Leitura verificada pelo CIO; fecho por ordem do operador (2026-11-27). Secção 3 do evidence_ref."
origin:    "Renumeração TD-035 → TD-036 (2026-11-26): o #64 (3899dea) registou o TD-035 = fugas E1–E4 do ShowSigner e o ramo fix/td-035-fanout-tempo (bb38362) usava o mesmo número. O commit de merge 8e64f68 passou o hook com os dois blocos; só o grep -c manual apanhou a colisão (~/lumyx-evidence/2026-11-26-td-fanout/renumeracao/06-controlo-negativo.txt)."
source_files: scripts/audit_gate.py, tests/test_audit_gate.py
context: |
  O gate verificava cada entrada isoladamente. Dois ramos podem escolher «o próximo número livre» e cada um passa
  sozinho; depois do merge, todos os achados, evidence_ref e commits que citam o id apontam para duas dívidas.
impact: |
  Ambiguidade de rastreio: o fecho de uma dívida podia ser lido como fecho da outra, e o gate (KB-012) não o via.
fix: |
  Regra 7 do gate: Gate.duplicados() corre sobre todas as entradas antes das verificações por TD; cada td_id com mais
  de uma entrada é Critical, seja qual for o status. Também pelo --check-td (filtra por id e mantém as duas).
  Fixture tests/fixtures/ledger_td_id_duplicado.md reproduz a forma real (open + pending-verification com o mesmo id).
fix_ref:   "Ramo fix/td-037-td-id-duplicado (2026-11-26): regra 7 + test_td_id_duplicado_e_critical + controlo test_td_id_distintos_nao_disparam_a_regra. tests/test_audit_gate.py 36 passed; 0 failed (local). A regra só se prova na CI do PR."
pending_gate: |
  CI do PR deste ramo lida job a job: gate suite (audit_gate + hook) com «test test_td_id_duplicado_e_critical ... ok»,
  «test test_td_id_distintos_nao_disparam_a_regra ... ok» e «test_audit_gate: 36 passed; 0 failed»; debt gate
  (audit_gate.py) com «Result: 0 Critical». O fecho (status closed, closed_on, closed_by) vai num commit posterior,
  depois dessa leitura (decisão do proprietário, 2026-11-26). evidence_ref, required_test e negative_control abaixo
  são a evidência LOCAL e ficam para o fecho.
review_by: 2026-12-15
evidence_ref: docs/evidence/td-037-td-id-duplicado-2026-11-26.md
required_test: test_td_id_duplicado_e_critical
negative_control: |
  Os mesmos testes contra o audit_gate.py de b4c3b7a (cópia por git archive): «test test_td_id_duplicado_e_critical
  ... FAILED» com «GATE BROKEN: td_id duplicado passou (exit 0): []». E o controlo do lado oposto: o mesmo ledger com o
  segundo id renumerado passa no gate novo (exit 0, sem achado «duplicado»). Secção 2 do evidence_ref.
```

---

## TD-038 — Testes de concorrência do led-pixel-engine lançavam a leitora sem barreira de arranque: com 0 leituras, uns reprovavam e outros davam verde vazio

```yaml
td_id:     TD-038
title:     "Classe (decisão do proprietário 2026-11-27): testes de concorrência do led-pixel-engine em que a leitora é lançada com spawn em `while !parar` e o escritor não espera por ela — a leitora pode não fazer nenhuma iteração. T1/T2/T5 reprovavam por `> 0` (2 ocorrências reais no windows); T3/T4 davam VERDE com 0 leituras"
severity:  Medium
status:    closed
closed_on: 2026-11-28
closed_by: "PR #70 (c3b9dd0, mergeado em 1975984). pending_gate cumprido e lido no log, job a job: (1) CI do PR, run 46137292750, 9/9 success — T1–T5 «... ok» em test (ubuntu-24.04), test (macos-26) e windows (allow-failure); miri (seqlock) 3/3 com M01/M05 mortos e árvore reposta; loom «TD-030 gate: OK — std 14 oráculos, loom 2/2, 7 canários mortos»; (2) medição «depois» PR #71 (28df81c, fechado sem merge), runs 46138787130/46138787137: N=30, T1–T5 ok 30/30 e leituras=0 em 0 nos 3 SO, patch de instrumentação dispensado (accept v3 §2), lado a lado com o «antes» do #69; aceite pelo CIO (2026-11-28); (3) CI da main 1975984, run 46138069440, 9/9 success, os mesmos números. Leituras em ~/lumyx-evidence/2026-11-27-td038-fix/ci-c3b9dd0/, ci-main-19759840/ e ~/lumyx-evidence/2026-11-28-td038-depois/ci-28df81c/ (TABELA.txt + SHA256SUMS). Secção 4 do evidence_ref, com os sha256 das TABELAS. Fecho por ordem do operador."
area:      TD-030 (seqlock do AudioShare)
origin:    "Ocorrência 1: run 45874977001/1, job 140099654308 windows (allow-failure), b4c3b7a — fallbacks_medidos_com_escritor_continuo, «TD030_FALLBACKS … leituras=0», reactive.rs:687:9 «assertion failed: leituras > 0»; repetição D-REP verde. Ocorrência 2 (outro teste, mesma classe): run 46082339639/1, job 140783924395 windows (allow-failure), ef0f1f2 — frescura_pelo_scalars_e_monotonia_por_leitor, reactive.rs:541:9 «assertion failed: lidas > 0»; não repetida (STOP). As duas em ~/lumyx-evidence/flakes.log. O proprietário alargou o TD à classe, sem TD-DRAFT à parte."
source_files: crates/led-pixel-engine/src/reactive.rs, crates/led-pixel-engine/src/seqlock.rs
context: |
  Inventário (accept v3 §3.2, código de ef0f1f2). Testes que PODEM correr em vazio:
    - T1 reactive::tests::frescura_pelo_scalars_e_monotonia_por_leitor (`> 0` existia: reprova);
    - T2 reactive::tests::fallbacks_medidos_com_escritor_continuo (`> 0` existia: reprova);
    - T3 reactive::adversarial_tests::audioshare_scalars_beat_timestamp_coherent_under_concurrency
      (sem `> 0`: VERDE vazio). É o required_test do TD-030 e do TD-002;
    - T4 reactive::adversarial_tests::audioshare_isolamento_entre_instancias (sem `> 0`: VERDE vazio);
    - T5 seqlock::tests::frescura_concorrente_monotonica_por_leitor (`> 0` existia: reprova).
  Testes que NÃO podem correr em vazio, e ficam como estão:
    - fallback_sob_contencao_forcada: `parar` só depois de 200 fallbacks, e um fallback exige escrita concorrente;
    - audioshare_miri_2thread_concurrent_no_ub: laços fixos de 32.
  Linha de base «antes» (accept §2), lida e aceite pelo CIO: PR #69 (fechado sem merge), runs 46084441257 e
  46084441204, 450/450 ok isolados com --exact, 0 com leituras=0; ~/lumyx-evidence/2026-11-27-td038-linha-de-base/.
  O --exact subestima o risco: as falhas reais foram no job windows completo (92 testes em paralelo).
impact: |
  T1, T2 e T5: falso vermelho no windows (allow-failure).
  T3 e T4 eram mais graves: verde sem exercitar o detetor. O T3 é o required_test do fecho do TD-030 e do TD-002.
  O TD-038 corrige-o sem reabrir o TD-030: o gate loom, os canários do Miri e o controlo C em arm64 são
  independentes do T3. O D11 depende deste TD (nota do proprietário, 2026-11-26).
fix_ref:   "ramo fix/td-038-barreira-de-arranque (base ef0f1f2). Barreira de arranque, só em #[cfg(test)]: `Arranque`/`Leitora` em reactive.rs mod tests (T1–T4); inline no T5 (seqlock.rs, sem novas menções a miri, canários M01/M05 intocados). O escritor espera, com prazo de 5 s, por uma leitura de cada leitora antes da 1.ª publicação e por outra depois de metade. T3 e T4 ganham `assert!(… > 0)` e imprimem o contador. A evidência do TD-030/TD-002 foi regenerada no mesmo commit (Q2: testes vigiados + gate loom + miri seqlock com canários, sem N=3000)."
evidence_ref: docs/evidence/td-038-barreira-de-arranque-2026-11-27.md
required_test: audioshare_scalars_beat_timestamp_coherent_under_concurrency
negative_control: |
  Mutação por SINAL (accept v3 §4), em cópias git archive com binários distintos. A leitora só arranca quando o
  escritor terminou OU está bloqueado à espera dela. 20/20 por teste:
    - antigo: T1/T2/T5 vermelhos pelo `> 0`; T3/T4 VERDES com 0 leituras;
    - novo: verde com contador > 0, mesmo sem as asserções `> 0`;
    - novo sem a espera do escritor: os 5 vermelhos pelo `> 0`.
  Evidência: docs/evidence/td-038-barreira-de-arranque-2026-11-27.md §2; ~/lumyx-evidence/2026-11-27-td038-fix/neg/.
pending_gate: |
  1. CI do PR de fix/td-038-barreira-de-arranque lida job a job, incluindo:
     - windows (allow-failure);
     - miri (seqlock): 3/3, canários M01/M05 mortos, árvore reposta;
     - loom.
  2. Medição «depois» por SO (accept §5.5): o mesmo método do PR #69 (N=30, os 5 testes, --exact --nocapture),
     com o patch de instrumentação dispensado porque T3/T4 já imprimem o contador.
  3. PR mergeado na main, com a CI da main lida job a job.
review_by: 2026-12-31
```

---

## TD-039 — A P10d do e2e aceita um `show_report.json` antigo, e numa árvore nova falha

```yaml
td_id:     TD-039
title:     "A P10d do ~/lumyx-e2e.sh só verifica que $LED_PLATFORM/show_report.json existe e é JSON: aceita um ficheiro de uma passagem antiga (falso verde, KB-012), e numa árvore nova falha porque o ficheiro não aparece depois do P10 (hipótese: SIGPIPE do grep -q, KB-013b)"
severity:  Medium
status:    open
origin:    "Achado no N1 (2026-11-28): e2e completo contra uma worktree nova de chore/show-gif-fora-do-git (1d2170f) → exit 1, «❌ FAIL P10d: ObservabilityReport missing or invalid». Repetido sobre a main 6142c02 numa worktree nova, com o mesmo método: a mesma falha, logo pré-existente. TD-DRAFT em ~/lumyx-evidence/2026-11-28-d2/e2e-baseline/TD-DRAFT-e2e-P10d.md."
source_files: crates/led-demo/src/main.rs, scripts/gates/lumyx-e2e.sh
context: |
  P10  (~/lumyx-e2e.sh:423): `cargo run -p led-demo --release 2>&1 | grep -q "Replay verified"`.
  P10d (~/lumyx-e2e.sh:451-458): `[ -f "$LED_PLATFORM/show_report.json" ]` + json.load. Não verifica que o
  ficheiro é desta passagem.
  Medido em 2026-11-28 (~/lumyx-evidence/2026-11-28-d2/e2e-baseline/TABELA.txt):
    - e2e numa worktree nova, em 1d2170f e em 6142c02: P10 PASS, P10d FAIL, exit 1, Failures 1 nos dois;
      no fim havia show.gif, show.lumyx e show_drone.json, mas não show_report.json;
    - a forma do P10 corrida isolada na mesma worktree: show_report.json escrito 5/5; sem pipe: escrito, exit 0;
    - ~/led-platform/show_report.json tem data 2026-07-11 04:24: com LED_PLATFORM=~/led-platform, a P10d lê-o.
  Hipótese (NÃO provada, nem reproduzida de forma determinística), classe KB-013(b): o grep -q sai no 1.º
  match e fecha o pipe. O println! seguinte do led-demo (main.rs:278) corre depois de escrito o
  show_drone.json (:277) e antes do show_report.json (:291). Com o pipe fechado entra em pânico por EPIPE, e o
  exit do cargo fica escondido pelo `if … | grep -q`. O padrão de ficheiros do e2e (drone sim, report não)
  é compatível com isto.
  O ~/lumyx-e2e.sh (fora do repo) e o scripts/gates/lumyx-e2e.sh (no repo, aqui em source_files) diferem
  (cmp: linha 44); a P10 e a P10d estão nos dois (no repo: scripts/gates/lumyx-e2e.sh:462 e :489-497).
impact: |
  Na árvore habitual (~/led-platform) a P10d pode dar VERDE sem que o led-demo desta passagem tenha escrito o
  relatório: falso verde (KB-012), porque o gate não prova a propriedade que nomeia. Numa árvore nova dá
  falso vermelho. Medium: o e2e não corre na CI, e o relatório não está no caminho do show ao vivo.
required_fix: |
  (a) a P10d só aceita um show_report.json desta passagem: apagado antes do P10, ou mtime posterior ao início;
  (b) o P10 sem pipe (saída para ficheiro, exit do cargo lido, grep depois; KB-013);
  (c) as duas cópias do e2e passam a ser uma, ou a diferença fica justificada.
falsification_required: |
  Com um show_report.json antigo presente e o led-demo impedido de o escrever, a P10d tem de ficar VERMELHA.
  Numa worktree nova, sem ficheiro prévio, a P10d tem de ficar VERDE.
review_by: 2026-12-31
```

---

## TD-040 — O pré-voo do daemon pode ser saltado por uma regressão no `run.rs` sem que os testes reprovem (K8–K11 da ronda 8d)

```yaml
td_id:     TD-040
title:     "O pré-voo do daemon pode ser saltado por uma regressão no run.rs sem que os testes reprovem: filtrar a saída do palco antes do `preflight` (K8–K11 da ronda 8d do falsificador R8.5c) deixa o pré-voo vácuo e o show arma e toca com WiFi ativo, com o gate inteiro verde"
severity:  High
status:    pending-verification
origin:    "Falsificador R8.5c v3, ronda 8d sobre abe35b8 (2026-11-29, ~/lumyx-evidence/2026-11-28-td029/r8d/FALSIFIER.md, sha256 6450d2d4…c343): FALSE_GREEN, 4 DENTRO da classe (a). Declarado como dívida pelo proprietário (decisão A, accept v3 adenda 3, sha256 46e17512…598e): o ciclo de mutações do TD-029 para e o R8.5c entra no #47 com estes 4 abertos. Área do ADR-0005."
source_files: crates/led-hal/src/network_guard.rs, crates/led-hal/src/saida_autorizada.rs, crates/led-daemon-bin/src/output.rs, crates/led-daemon-bin/src/stage.rs, crates/led-daemon-bin/src/run.rs, crates/led-daemon-bin/src/preflight.rs, crates/led-daemon-bin/clippy.toml, crates/led-protocols/clippy.toml
context: |
  O código atual está certo: no abe35b8, o binário real com o en0 ativo recusa (`network_refused`) em todos os
  cenários abaixo. O que falta é força dos testes: estas mutações do run.rs passam o gate inteiro (1262/0/10, clippy 0
  no host e com x86_64-pc-windows-gnu) e, no binário real, armam e tocam (journal: `preflight_vacuous` «sem --output» ao
  lado de `output_open`). Medido só software_sent (TEST-NET-1), não hardware_received.
  Plataformas medidas:
  - Gate (os K8–K11 sobrevivem):
    - macOS x86_64 (r8d, abe35b8);
    - Linux ubuntu-24.04 (CI run 47113213543, PR #77 de medição, sobre 9c7926e): 1258/0/10, clippy 0;
      ~/lumyx-evidence/2026-11-28-td029/ci-79dd1b2/TABELA.md.
  - Binário real a armar e tocar: só macOS.
  - Windows: só o clippy cruzado (lint); os testes, NOT_MEASURED.
    K8  apply_ipc, pré-voo do load: `stage.as_ref().filter(|_| !<algum alvo loopback>)` — rig misto, nas 2 ordens;
    K9  run_with_control_com, show inicial: o mesmo filtro no `preflight_e_registar` — `--socket` + show + rig misto;
    K10 apply_ipc: `filter(|_| !cfg.output[0].starts_with("127."))` — loopback primeiro;
    K11 apply_ipc: `filter(|_| cfg.integrity == Integrity::AssumedByOperator)` — modo ledctl sem --assume-integrity.
  São o G1L/G1F/G1I da ronda 8c deslocados do `guarda_para` para o ARGUMENTO do pré-voo. O estrutural da adenda 2
  (`g1_a_guarda_so_nasce_no_guarda_para_e_os_dois_chamadores_sao_exatos`) fixa quem constrói a guarda, não o que entra
  no pré-voo. Os testes de guarda injetada (`sonda_de_rede.rs`) usam sempre AssumedByOperator e só alvos de rede.
  Padrão: DENTRO da classe (a) em 4 rondas seguidas (8, 8b, 8c, 8d), fechados por exemplo e não por classe — mais testes
  sobre a orquestração deslocam o próximo sobrevivente; por isso a correção é de fronteira, não de teste.
impact: |
  Hoje nenhum: o comportamento recusa. Uma regressão futura no run.rs (um filtro, um atalho «loopback não tem fio», uma
  condição de integridade) reabriria o show sobre WiFi ativo — o que o ADR-0005 proíbe — com a CI verde e o journal a
  registar um pré-voo vácuo em vez de uma recusa.
required_fix: |
  Mudar a fronteira para o PONTO DE EFEITO: abrir uma saída de rede exige uma prova, em forma de tipo, que só a
  WifiBlockGuard emite depois de um check com sucesso (sem construtor público; o override do operador produz uma prova
  distinta e registada). Contornar a orquestração — saltar ou esvaziar o pré-voo — deixa de compilar. Toca no ADR-0005
  e no led-hal (produção): accept próprio, aprovado pelo proprietário, DEPOIS do merge do #47.
falsification_required: |
  K8–K11 nas formas exatas da ronda 8d (r8d/runs/K8…K11/mutacao.diff) deixam de compilar (`error[E`) ou ficam vermelhos
  por `panicked at`; o mesmo para G1L/G1F/G1M/G1A/G1I (ronda 8c) e para um filtro novo sobre qualquer campo da Config.
  Controlo negativo: uma saída de rede aberta sem a prova não compila.
fix_ref:   "Ramo fix/td-040-saida-autorizada (base 8016111), accept v2 sha 3667955a…e76c + plano sha 96e3d09d…c1ce, aprovados pelo proprietário a 2026-12-04 (P1–P6). F1 fd700da: led-hal emite a SaidaAutorizada (campos privados; autorizar/autorizar_com_override com um só check; so_loopback pura; WifiActive nunca emite; ProbeUnavailable só com o override), sonda injetável (com_sysfs/com_comandos/nao_suportada, proibidas em produção por estrutural do workspace), AssumeNoWifi movido para o led-hal. F2 f32f032: &WifiBlockGuard concreto no pré-voo e no run.rs (FM1/G1* → E0308); os estruturais G1 da adenda 2 substituídos por «zero PermissiveGuard / dyn NetworkGuard / impl NetworkGuard na produção do led-daemon-bin» (P2). F3 504d1db: OutputManager::open(cfg, &prova) recusa um alvo não coberto antes de qualquer socket; Stage::preparar + Preparado::abrir; preparar → pré-voo → abrir nos 3 caminhos; network_ok = há prova (P5); D1 alterada (Q4); hwcheck opção (a) (P3). ADR-0005 Emenda 1 (F4, para revisão). F6 (accept v3 sha cf998c2b…a14f, decisões do proprietário de 2026-12-05 sobre o F5/STOP.md): o falsificador F5.2 achou o P2 (blackout com DdpBackend fora do open, gate verde) DENTRO da classe (a); o estrutural Q5 deixa de usar uma lista escrita à mão e DERIVA as primitivas (ponto fixo sobre o fonte de produção do led-protocols e do led-player, semente = tipos de socket), lê o interior das macros (P1) e tem um piso anti-vácuo; a descoberta ArtPoll do pré-voo é exceção nomeada (accept-v2 §3.3). F8 (accept v4 sha 8ae9e3be…57c3, decisões do proprietário de 2026-12-05 sobre o F7/STOP.md 6596659a…e534): a ronda final do falsificador (F7) achou o P2b (UdpSocket::bind dentro de thread_local!{}, invisível ao syn) DENTRO da classe (a); a classe fecha por ARQUITETURA: clippy.toml no led-daemon-bin (sockets do std/tokio/socket2, as primitivas do led-protocols por tipo e por todas as fns associadas sem self, o DdpOutput) e no led-protocols (sockets do std e do tokio, 26 expect por item); deny nas raízes, forbid nos módulos e bins sem ponto autorizado; pontos autorizados: OutputManager::open, ArtPollPresence::probe e, no lumyx-hwcheck (TD-041), medir_artpoll e ler_json_info; o gate os_lints_de_saida_so_cedem_nos_pontos_autorizados fixa o censo exato dos atributos de lint (71), proíbe build.rs/include!/#[path]/[lints] e exige que o clippy.toml contenha toda a API derivada pelo estrutural syn, que fica secundário. §7 da accept-v2 corrigida: «nenhum socket sem prova»; K8r/K10r/K11r FORA → TD-043. F9 (accept v4 adenda 1 sha 2c7fc831…6c54): o P5 é residual declarado (output.rs:776 passa a review_required); a regra «só loopback» tem UMA exceção declarada, o tests/sonda_de_rede.rs (TEST-NET-1, a guarda tem de ser consultada), fixada pelo gate so_o_sonda_de_rede_usa_test_net_1; o required_test passa a só loopback (o caso «mista» → «3 alvos»); main.rs: os testes de parsing passam a 127.0.0.1; ADR-0005 Emenda 1 aprovada. F10 (accept v4 adenda 2 sha 59533868…8027, decisões do proprietário de 2026-12-06 sobre a CI do #79): no clippy 1.100.1 (o stable da CI) um `use std::net::{…}` com chavetas deixou de disparar o lint e 5 expect ficaram por cumprir; local passa ao mesmo stable; sonda, P2…P2f e N-cobertura refeitos no 1.100.1 ANTES de mexer (nenhuma forma escapou); os 6 expect sobre `use std::net::{…}` saem (cada uso já está num item com expect; nenhum expect novo, nenhum allow); censo 71 → 65; o `for` de 1 elemento do gate (single_element_loop no 1.100.1) passa a let; passo «Clippy — canários do TD-040» no job test (Linux): scripts/gates/td040_clippy_canarios.sh aplica P2…P2f e as sentinelas e exige que o clippy -D warnings reprove cada um numa linha do patch e nomeie cada entrada do clippy.toml. F12 (adenda 4 P-a, decisões do proprietário de 2026-12-07/08; patches v2 da sandbox aplicados no Mac: 0b6a7c6 + 9aff96d): a proveniência da prova vem da Fonte da guarda e não do nome (WifiBlockGuard::sonda_real() faz match em Fonte; a SaidaAutorizada regista injetada num campo privado; getter de_sonda_injetada); OutputManager::open recusa uma prova de sonda injetada fora de cfg(test) (PermissionDenied antes da cobertura e de qualquer socket); a feature sonda-injetavel da ronda 1 (patches v1, só na sandbox, nunca no repo) foi abandonada porque --all-targets/--all-features a deixavam passar; A2 com alvos de rede (TEST-NET-2/3 só como alvos recusados) e 2.º required_test a_saida_recusa_alvos_de_rede_que_a_prova_nao_cobre; os 7 testes que abrem saídas com sonda injetada passam para src/testes_sonda_de_rede.rs sob cfg(all(test, unix)); 0005 (Mac): type alias no teste pelo clippy::type_complexity do 1.100.1; 9aff96d (ronda 3, CI 48044995298): canários com CARGO_TERM_COLOR=never + guarda ESC, e o teste dos 7 movidos normaliza CRLF. Risco residual declarado e aceite: um RUSTFLAGS=--cfg test deliberado desliga a recusa (o gate nenhum_caminho_de_build_liga_cfg_test só vê ficheiros do repo). F13 (accept v4 adenda 5, decisões do proprietário de 2026-12-09 sobre a ronda G2 independente em a8b05c3: A2o, A2r e A6a sobreviventes confirmados; A7 medido): os pontos de decisão da proveniência têm FORMA EXATA verificada por syn (a 1.ª instrução do OutputManager::open é `if prova.de_sonda_injetada() && !cfg!(test) { return Err(…PermissionDenied…) }`; `let injetada = !self.sonda_real();` único; de_sonda_injetada() = `{ self.injetada }`; o match de sonda_real() braço a braço), o que mata qualquer conjunção extra (cfg!/env!/std::env); o mod testes_sonda_de_rede e os seus testes têm os atributos exatos (A6a); o script td040 ganha D (a prova injetada recusada em --release) e E (censo de 56 testes do TD-040 pelo --list, td040_censo_testes.txt); TEST-NET-2/3 só em testes e num conjunto exato de 5 ficheiros; o audit_gate casa o caminho completo quando o required_test tem `::` (A7) e o TD-040 passa a caminhos completos; N_GATE 39."
evidence_ref: docs/evidence/td-040-saida-autorizada-2026-12-04.md
required_test: output::tests::a_saida_so_abre_os_alvos_que_a_prova_cobre, output::tests::a_saida_recusa_alvos_de_rede_que_a_prova_nao_cobre
negative_control: |
  Por fatia, em cópias git archive do commit, um CARGO_TARGET_DIR por variante, binários com sha distinto (evidence_ref §3):
  F1 9/9 (prova fabricada → E0451; PermissiveGuard.autorizar → E0599; derive Clone, any/all, emissão com ProbeFailed
  sem flag ou com WifiActive, fonte injetada e token fora do parser em produção → vermelhos); F2 6/6 (FM1, G1M, G1L →
  E0308; dyn NetworkGuard e fonte injetada → estruturais); F3 8/8 (sem cobertura → required_test; cobertura depois do
  construtor e SacnDevice no run.rs → estrutural Q5; palco sem prova → E0061; prova fabricada → E0451; D1 revertida e
  prova com WifiActive → tabela + coerência). C0 verde em cada fatia.
  F6 4/4 (estrutural Q5 derivado; ~/lumyx-evidence/2026-12-04-td040/F6/neg, cópia git archive 2c3e5b6 + f6.diff sha
  0ef12785…b31c, target por variante, 6 binários com sha distinto): N1 o P2 exato → panicked (DdpBackend em
  OutputConfig::apagar_o_rig + use ProtocolBackend); N2 primitiva nova fictícia no led-protocols (NovaSaida) usada no
  run.rs → panicked, sem tocar no teste; N3 a P1 (construtor dentro de vec![…]) → panicked; N4 semente vazia → piso
  vermelho. C0 antes e depois verde.
  F8 (fronteira por arquitetura, accept v4 §3; ~/lumyx-evidence/2026-12-04-td040/F8/neg, cópia git archive 4e028cb +
  f8.diff sha 255a6f1e…6282, target por variante; oráculo = exit 101 + `error: use of a disallowed …` numa linha da
  mutação, 0 error[E): as formas exatas do falsificador P2, P2a, P2b (dentro de thread_local!), P2c, P2d2, P2e2 e P2f
  → vermelhas no clippy -D warnings; P2b vermelho também com --target x86_64-pc-windows-gnu; N-cobertura (cada
  entrada do clippy.toml usada uma vez) 41/41 no daemon e 15/15 no led-protocols; N-gate (allow a mais,
  allow(clippy::style), entrada apagada do clippy.toml) → panicked no gate; C0 antes/depois e W-C0 verdes.
  F9 (~/lumyx-evidence/2026-12-04-td040/F9/neg, cópia git archive b1bfaec + f9-testes.diff sha a5c1d129…178a, target por
  variante, 4 binários com sha distinto): NX1 TEST-NET-1 num 2.º ficheiro (e2e_output.rs) → panicked; NX2 os testes de
  parsing do main.rs de volta a 192.0.2.10 → panicked; C0 antes e depois verdes. O P5 exato NÃO é apanhado (residual).
  F10 (clippy 1.100.1; ~/lumyx-evidence/2026-12-04-td040/F10, cópias git archive a405548, target por variante): P2, P2a,
  P2b, P2c, P2d2, P2e2, P2f e W-P2b → vermelhos na linha da mutação; N-cobertura 41/41 e 15/15; depois da correção,
  N-gate NG1–NG3 e NG4 (o expect reposto num `use std::net::{`) → panicked no censo; NG0 ok. Na CI, o passo dos
  canários repete P2…P2f e a N-cobertura em cada run (Linux).
pending_gate: |
  1. F5 → STOP (P2) → F6 (accept v3); F7 ronda final → FALSE_GREEN (P2b, DENTRO da classe (a)) → STOP
     (~/lumyx-evidence/2026-12-04-td040/F7/STOP.md, sha256 6596659a…e534). Corrigido no F8 (accept v4): a fronteira
     passa a ser arquitetural (lints do clippy). Por decisão do proprietário, SEM nova ronda do falsificador: a prova
     é o conjunto fixo de controlos negativos do F8 (todos vermelhos, C0 verde). Ledger-keeper F8 feito (DRIFT de
     texto, corrigido no F9). F9: P5 residual + review_required de output.rs:776; exceção «só loopback» = só o
     sonda_de_rede.rs (gate); ADR-0005 Emenda 1 aprovada. CI do #79 em a405548: clippy 1.100.1 vermelho nos 3 SO
     (expect por cumprir) → F10 (adenda 2): expect fora dos `use`, canários do clippy na CI.
  2. CI do PR lida job a job (ubuntu-24.04, macos-26, windows-2025 incluídos): o required_test «... ok» e a contagem.
  3. Merge pelo proprietário e CI da main lida job a job. Só então closed, com a evidência de CI na região de prova.
review_required: "Mudanças a crates/led-hal/src/network_guard.rs, crates/led-daemon-bin/src/run.rs, crates/led-daemon-bin/src/preflight.rs, ao ponto autorizado crates/led-daemon-bin/src/output.rs:776 (`OutputManager::open`, o único `#[expect]` de saída de show: um envio a mais dentro dele — o P5 da F7 — fica dentro do ponto de confiança, da natureza da classe (b), e só a revisão o apanha; decisão do proprietário de 2026-12-05) e ao ADR-0005 exigem revisão do proprietário antes do merge: o required_fix toca o led-hal (produção) e o ADR-0005, e o review_required do TD-029 cai quando o TD-029 fechar. Declarado, não imposto por ferramenta: sem CODEOWNERS (decisão do proprietário, 2026-11-28)."
review_by: 2027-01-31
review_by_note: "Era 2026-12-31. Prorrogado por decisão do proprietário (2026-12-26): os sobreviventes B1-const e B7 da G2 passavam na revisão 12; a revisão 13 fecha-os e falta medi-la na CI e por um revisor independente."
```

---

## TD-041 — O `lumyx-hwcheck` e o `led-player` enviam frames ao rig sem guarda de WiFi (ADR-0005)

```yaml
td_id:     TD-041
title:     "Dois binários abrem saída de show para o rig sem nenhuma guarda de rede: o lumyx-hwcheck (`OutputManager::open` em bin/lumyx-hwcheck.rs:324, no `abrir_com_prova` chamado em :339, :386, :430) e o led-player (`DdpOutput::bound` em main.rs:376, `ArtNetDevice::unicast` em main.rs:412). Com o WiFi ativo, enviam na mesma — o que o ADR-0005 proíbe para saída ao vivo"
severity:  High
status:    open
origin:    "Recon do accept do TD-040 (2026-12-04, só leitura sobre 537da60, ~/lumyx-evidence/2026-12-04-td040/accept.md §3.1 A4/A5): grep sem `Guard`/`check_network` em crates/led-player/src e em bin/lumyx-hwcheck.rs. Registado por decisão do proprietário (2026-12-04, decisão A). O TD-029 fecha à mesma: o seu âmbito era o pré-voo do daemon."
source_files: crates/led-daemon-bin/src/bin/lumyx-hwcheck.rs, crates/led-player/src/main.rs
context: |
  Por leitura, não executado. O daemon (led-daemon-bin, `run.rs`) consulta a WifiBlockGuard no pré-voo (TD-029); estes
  dois binários não passam pelo pré-voo nem consultam guarda nenhuma:
  - lumyx-hwcheck (GS4.5): mede alcance, latência e jitter contra hardware real; envia frames por `OutputManager::open`
    + `send` (:339, :386, :430, pelo `abrir_com_prova` de :315; o open em :324). A 1.ª luz (2026-07-20) mediu de propósito sobre WiFi — medir WiFi é um uso legítimo,
    mas hoje não é explícito nem registado.
  - led-player: saída de show DDP (:376) e Art-Net (:412) direto para o rig; usado nos burn-ins.
  Não são o daemon, mas abrem a mesma classe de saída (pixels ao vivo).
impact: |
  Um show ou um burn-in pelo led-player, ou uma medição pelo hwcheck, corre sobre WiFi ativo sem aviso nem registo.
  Não observado como defeito em palco; a regra do ADR-0005 não é executável nestes dois caminhos.
required_fix: |
  Guarda obrigatória nos dois binários antes de abrir a saída para alvos de rede. No hwcheck, medir sobre WiFi só com
  uma flag explícita, que produz uma origem `Medicao` registada no relatório. Alinhar com a prova por tipo do TD-040
  (`SaidaAutorizada`) depois de esta existir. Accept próprio, aprovado pelo proprietário; toca o ADR-0005.
falsification_required: |
  Com a guarda a reprovar (WiFi ativo ou sonda falhada): o player e o hwcheck não abrem socket para o alvo de rede
  (contador de binds, não ausência de frames). O hwcheck com a flag mede e o relatório diz `Medicao`; sem a flag, recusa.
  Controlo negativo: remover a chamada à guarda → vermelho.
progress: |
  2026-12-04 (TD-040 F3, 504d1db, opção (a) do proprietário — P3): o lumyx-hwcheck passou a abrir a saída só com uma
  SaidaAutorizada (so_loopback, senão a WifiBlockGuard real): sobre WiFi ativo ou sonda falhada RECUSA medir
  (Veredito::NaoMedido) até este TD trazer a flag explícita com origem `Medicao`. O led-player continua sem guarda.
review_by: 2026-12-31
```

---

## TD-042 — A `SaidaAutorizada` não tem prazo: um palco aberto com uma prova antiga sobrevive a um `load` recusado (ADR-0005)

```yaml
td_id:     TD-042
title:     "A prova de rede do TD-040 vale só no instante de abrir: a SaidaAutorizada não tem prazo nem é reavaliada, e um palco aberto com uma prova antiga continua vivo depois de um load cujo pré-voo recusa (V1 do falsificador F5.2)"
severity:  High
status:    open
origin:    "Falsificador F5.2 do TD-040 sobre 2c3e5b6 (2026-12-05, ~/lumyx-evidence/2026-12-04-td040/F5/falsifier/FALSIFIER.md, sha256 47089e3f…0ec3), observação V1, classificada FORA da fronteira «abrir sem prova» e NÃO medida. Registado por decisão do proprietário (2026-12-05, decisão 5 sobre o F5/STOP.md ed41fd5b…2b35). Área do ADR-0005."
source_files: crates/led-daemon-bin/src/run.rs, crates/led-daemon-bin/src/stage.rs, crates/led-hal/src/saida_autorizada.rs
context: |
  Por leitura, não executado [INFERIDO]. O TD-040 põe a fronteira no ponto de efeito: `OutputManager::open` exige uma
  SaidaAutorizada que cubra cada alvo. A prova é consumida no `abrir` e largada a seguir; não tem prazo e não é
  reavaliada enquanto o palco vive. Um load novo cujo pré-voo recusa (por exemplo, o WiFi ligou-se entretanto) não
  abre um palco novo, mas, pela leitura do falsificador, não fecha o anterior: o palco antigo continua a emitir com a
  prova de um momento em que não havia WiFi. O teste `cada_load_decide_com_o_resultado_da_sua_propria_sonda`
  (tests/sonda_de_rede.rs) cobre a decisão por load, não o fecho do palco anterior.
impact: |
  Possível emissão de show sobre WiFi ativo depois de uma recusa, o que o ADR-0005 proíbe, sem regressão de código:
  basta a ordem «palco aberto → WiFi liga → load recusado». Não observado; NOT_MEASURED.
required_fix: |
  Primeiro medir: um teste que abre o palco sem WiFi, liga o WiFi na sonda injetada, faz um load e observa o fio (só
  loopback, com recetor local). Se o palco antigo continuar a emitir: decidir a política (fechar o palco numa recusa;
  prova com prazo; reavaliação periódica) num accept próprio aprovado pelo proprietário. Toca no ADR-0005 e na
  orquestração do run.rs.
falsification_required: |
  Com o palco aberto e a sonda a passar a WiFi ativo, um load recusado deixa 0 quadros no recetor depois da recusa
  (recetor loopback, não a ausência de output_open). Controlo negativo: retirar o fecho/reavaliação → o teste fica vermelho.
review_by: 2026-12-31
```

---

## TD-043 — Nenhum teste observa o fio depois de um `load` por IPC: uma regressão que arma e toca sem saída passa o gate (K8r/K10r/K11r)

```yaml
td_id:     TD-043
title:     "Nenhum teste faz um load por IPC com uma saída em loopback e observa os frames: um filtro no argumento do pré-voo do apply_ipc (K8r, K10r, K11r da ronda final F7 do TD-040) faz o load armar e tocar SEM saída, com o gate inteiro verde"
severity:  Medium
status:    open
origin:    "Falsificador F7 (ronda final) do TD-040 sobre 4e028cb (2026-12-05, ~/lumyx-evidence/2026-12-04-td040/F7/falsifier/FALSIFIER.md, sha256 6c6591ea…afdd): K8r, K10r e K11r verdes. Classificados FORA da fronteira do TD-040 («nenhum socket sem prova») pelo proprietário (decisão 3 sobre o F7/STOP.md 6596659a…e534) e registados como dívida de teste (accept v4 §4, sha256 8ae9e3be…57c3)."
source_files: crates/led-daemon-bin/src/run.rs, crates/led-daemon-bin/tests/e2e_output.rs, crates/led-daemon-bin/tests/sonda_de_rede.rs
context: |
  Com o TD-040, sem prova não há palco (preflight.rs:444, run.rs:463). Os K8–K11 da ronda 8d deixaram de poder abrir
  um socket sem prova. Mas as formas K8r, K10r e K11r (o mesmo filtro, agora sobre o argumento do pré-voo do load
  por IPC) continuam verdes: o pré-voo fica sem saída, não emite prova, e o load arma e toca sem palco. Não há tráfego
  de rede, mas o operador vê «a tocar» sem nenhum frame a sair [VERIFICADO por leitura pelo falsificador F7; o gate
  verde está na evidência F7/falsifier/K8r…, K10r…, K11r…]. Nenhum teste faz um load por IPC com uma saída em loopback
  e conta os frames no recetor.
impact: |
  Uma regressão funcional silenciosa: um show «a tocar» sem saída, com a CI verde. Não viola o ADR-0005 (não há
  socket); viola a expectativa do operador e do read-model.
required_fix: |
  Um teste de integração (só loopback, com recetor local) que faz um load por IPC com um rig de loopback e exige
  frames no recetor depois do play, nas 3 formas: rig misto (K8), loopback primeiro (K10) e sem --assume-integrity
  (K11). Accept próprio.
falsification_required: |
  K8r, K10r e K11r (F7/falsifier/<forma>/mutacao.diff) ficam vermelhos por `panicked at` no teste novo. Controlo
  negativo: o código limpo passa, com N frames > 0 no recetor.
review_by: 2026-12-31
```

---

## TD-044 — O `net_time` e o `prometheus` do led-hal abrem sockets de rede fora das listas do TD-040 (wontfix)

```yaml
td_id:     TD-044
title:     "O led-hal abre sockets de rede no net_time (UDP, NTP) e no prometheus (TCP, exportador de métricas) sem passar pela SaidaAutorizada nem pelas listas do clippy.toml do TD-040"
severity:  Low
status:    wontfix
origin:    "Ledger-keeper da F8 do TD-040 (2026-12-05, ~/lumyx-evidence/2026-12-04-td040/F8/ledger/LEDGER.md, K2/P9): residual declarado no accept v4 (NOT_MEASURED). Decisão do proprietário (2026-12-05, Q6): wontfix, com a razão da accept-v2 §3.3."
context: |
  crates/led-hal/src/net_time.rs (UdpSocket::bind em :53 e :101) e crates/led-hal/src/prometheus.rs (TcpListener::bind
  em :92). Não são saída de show: sincronização de relógio e monitorização. O led-daemon-bin não os usa hoje
  [VERIFICADO por grep em b1bfaec]. O clippy.toml do daemon não os lista.
decision: |
  wontfix. A accept-v2 §3.3 põe fora do âmbito do TD-040 o que não é saída de show: o ADR-0005 permite WiFi para
  configuração e monitorização. O net_time e o prometheus são isso.
caveats: |
  Até à revisão 12 do TD-040, se o daemon passasse a chamar o net_time ou o prometheus, nada o assinalava (ataque B7 da
  G2). Desde a revisão 13 (decisão do proprietário, 2026-12-26) o gate `o_daemon_so_nomeia_a_rede_nos_sitios_aceites`
  reprova: o wontfix vale para os sockets existirem no led-hal, não para o daemon os usar.
revisit_when: |
  Quando o led-daemon-bin (ou outro binário de show) passar a depender do net_time ou do prometheus, ou quando um
  deles passar a enviar dados de show.
```

