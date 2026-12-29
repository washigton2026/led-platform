# LUMYX Knowledge Base — Permanent Failure Records

Each entry represents a class of bug that has been permanently closed by a
detector (test or lint) so it can never silently recur.

Format per entry: KB-ID, class, root cause, prevented_by, detector, status.

---

## KB-010 — cargo fix slice-panic hazard

```yaml
kb_id:        KB-010
bug_class:    "cargo-fix converts safe empty range into panicking slice"
root_cause:   |
  cargo fix / clippy::needless_range_loop rewrites:
    for i in start..end.min(total) { s[i] = v; }
  into:
    let end = end.min(total);
    s[start..end].fill(v);

  When `start > total`, the original range is safely empty (no-op).
  The slice form `s[start..end]` where start > end PANICS at runtime.
  Affected: audio-core/src/capture.rs k=7 iteration (start=216000 >
  total=192000), breaking mock_beat_impulses_detected.
prevented_by: |
  Always use an explicit guard when converting range-indexed writes to
  slice operations:
    let end = (start + n).min(total);
    if start < end { s[start..end].fill(v); }
  OR suppress the lint and keep the indexed loop:
    #[allow(clippy::needless_range_loop)]
    for i in start..end.min(total) { s[i] = v; }
detector:     |
  Test: audio-core::capture::mock_adversarial_tests::mock_hop_window_past_buffer_end_no_panic
  Exercises start > total on k=0..4 with start = total + k*interval.
  Proves that the guard prevents panic for all out-of-bounds windows.
first_seen:   2026-06-17
linked_debt:  NEW-TD-009 (see ledger)
status:       permanent
notes:        |
  The fix is the guard `if start < end`. The lesson applies to any
  pattern where a range-indexed loop is converted to slice indexing —
  always verify that start ≤ end before slicing. clippy::needless_range_loop
  is safe to apply ONLY when the loop has a single array accessed by `i`
  AND there is no possibility of `i` being used as a general offset that
  could produce inverted ranges.
```

---

## KB-009 — zip() iterator overhead breaks debug-mode timing budgets

```yaml
kb_id:        KB-009
bug_class:    "Iterator zip() adds overhead that breaks wall-clock timing tests in debug builds"
root_cause:   |
  cargo fix / clippy::needless_range_loop rewrites hot-path indexed loops:
    for i in 0..N { out[i] = buffer[i].process(); }
  into:
    for (o, b) in out.iter_mut().zip(buffer.iter()) { *o = b.process(); }

  The zip() version is semantically correct but adds iterator state machinery
  that, in debug builds (no inlining, no optimizations), can be 3-5x slower.
  Affected: audio-core/src/fft.rs (magnitude_spectrum) and beat.rs (flux loop),
  breaking mock_analyze_all_realtime_speed (<1s) and classifier_10k_frames_fast
  (<2000ms debug budget).
prevented_by: |
  When a hot-path loop accesses two arrays simultaneously, suppress the lint:
    #[allow(clippy::needless_range_loop)]
    for i in 0..N { ... }
  Document WHY: "zip() adds debug-mode overhead that breaks timing budgets".
detector:     |
  Tests: mock_analyze_all_realtime_speed, classifier_10k_frames_fast
  Both assert wall-clock budgets and will regress if zip() is introduced
  in the FFT/beat-detection hot path.
first_seen:   2026-06-17
linked_debt:  TD-003 (TEST-WALLCLOCK-001 — timing tests regress under system load)
status:       permanent
notes:        |
  The #[allow] is placed WITH a comment explaining the performance reason.
  Future reviewers must not remove the allow without re-running the timing
  tests in release mode to verify correctness.
```

---

## KB-011 — AudioFeatures cross-thread: snapshot coerente obrigatório

```yaml
kb_id:        KB-011
bug_class:    "Cross-thread AudioFeatures lida campo-a-campo viola coerência semântica"
root_cause:   |
  AudioScalars contém campos semanticamente acoplados:
    beat: bool  +  timestamp_ms: u64
  BeatFlash verifica: `beat && timestamp_ms != last_beat_ts`
  Se beat e timestamp_ms chegam de publishes DIFERENTES (tearing), o detector
  de "novo beat" misfires: pode disparar flash extra ou perder beat.

  Instâncias que falharam neste projeto:
  1. Per-field atomics (60afc4a): 7 loads separados = incoerente.
     beat@publish_N+1, timestamp_ms@publish_N → falsa identidade de beat.
  2. RwLock<AudioScalars> (57f7722): coerente, mas adquiria lock no render
     hot-path por frame (RT-LOCK-RENDER-001 ainda disparava).

prevented_by: |
  Publicar AudioScalars SEMPRE como struct inteira via transporte atômico:
    - ArcSwap<AudioScalars>: store() = um swap atômico de ponteiro;
      load() = um load atômico, sem lock, sem tearing. (solução adotada)
    - tokio::sync::watch<AudioScalars>: borrow() retorna guard coerente
      (mas usa RwLock internamente; adequado se tokio já for dep do crate).
  NUNCA armazenar campos de AudioScalars em atomics separados — mesmo que
  cada campo individualmente seja correto, a combinação pode ser incoerente.

detector:     |
  Test: led-pixel-engine::reactive::adversarial_tests::
        audioshare_scalars_beat_timestamp_coherent_under_concurrency
  Publica 10k frames alternando beat=true/false com timestamp_ms par/ímpar.
  Leitor verifica invariante: beat == (timestamp_ms % 2 == 1) em cada snapshot.
  Qualquer tearing entre os dois campos viola o invariante → teste falha.
  Com per-field atomics: ~5000 violações em 10k frames.
  Com ArcSwap: 0 violações.

grep_detector: |
  grep -n 'load(\|borrow()' crates/led-pixel-engine/src/reactive.rs
  → dentro de scalars(): deve ser 1 chamada, sem read()/write()/lock().
  N loads separados = KB-011 violation.

first_seen:   2026-06-19
linked_debt:  TD-002 (RT-LOCK-RENDER-001)
status:       permanent
notes:        |
  A regra generaliza além de AudioScalars: qualquer struct cujos campos têm
  invariante semântico entre si (ex.: (sequence_num, payload), (beat, ts))
  deve ser publicada como unidade atômica. Campos individuais podem ser
  atômicos apenas se forem semanticamente independentes.
```

---

## KB-012 — False-green gate: verificação que passa sem exercitar a propriedade

```yaml
kb_id:        KB-012
bug_class:    "False-green gate — um gate que passa sem poder reprovar a propriedade que afirma verificar"
root_cause:   |
  Um gate de evidência é inválido se não há execução descrita que o reprovaria.
  Instâncias desta sessão que ilustram a classe:

  1. assert!(results.len() >= 183)  — slack de 4 absorve variância; reprova só
     num colapso catastrófico. O assert correto é assert_eq!(187) que reprova
     se um único hop for perdido. (Confirmado: 10/10 runs = 187 exato.)

  2. Miri com N=0 testes rodados — "passou" sem exercitar nada. O gate correto
     exige N > 0 com teste concorrente que tenha scheduling adversário.

  3. Testes de lock corretos (passam com RwLock e com ArcSwap igualmente) não
     distinguem o fix — o gate correto é o de coerência com 10k frames que
     SÓ passa com snapshot coerente (tearing produziria ~5000 violações).

  Forma canônica do bug: "o gate não tem controle negativo" — nenhum run
  concreto descrito que o reprovaria.

prevented_by: |
  Todo gate de evidência DEVE declarar seu negative_control:
    qual é o run (input, N, condição) que faria este gate FALHAR?

  Se você não consegue descrever esse run, o gate não prova nada.

  Regra de fechamento simétrica para TD e KB:
    TD status=closed exige: fixed_in + evidence_ref + negative_control + detector silencioso.
    KB status=permanent exige: invariant + detector + teste (já existia).
    Antes desta KB: TD.closed era status honorífico; KB.permanent era verificado.
    Depois: mesma barra para ambos.

detector:     |
  audit_gate.py verifica automaticamente (regras completas: docstring de scripts/audit_gate.py,
  que é a fonte — esta lista resume-a em 2026-10-07):
  1. Todo TD com status=closed tem evidence_ref (ficheiro existente) e negative_control
     (não-vazio). Falta de qualquer um → Critical (não há rebaixamento automático).
  2. A evidência tem `N passed; 0 failed` com N > 0; «0 passed» é rejeitado.
  3. Cada source_file está fixado por `watched: <path> sha256:<hex>`; conteúdo diferente →
     stale (Critical); vigiado ilegível/inexistente → Critical. Sem git.
  4. Com required_test: uma região de prova com a linha estruturada do teste que passou,
     nenhum FAILED dele e um resumo N>0.
  5. pending-verification é estado válido dentro do review_by; Critical depois.
  O gate NÃO verifica `fixed_in` nem «detector silencioso» (a regra de fechamento acima é
  mais exigente do que o gate — o resto é revisão humana).

negative_control: |
  Um gate que fecha TD-006 com assert!(>= 183) deveria ser reprovado pelo
  audit_gate. O gate só passa quando o assert é assert_eq!(187) — que reprova
  se results.len() == 186.

first_seen:   2026-06-19
status:       permanent
notes:        |
  Esta KB é meta: ela protege o sistema de governança de si mesmo.
  O critério de adição de campo ao schema: cada campo novo deve ter pago
  seu lugar pegando um erro real desta sessão.
    evidence_ref:     → pega "fechado em chat sem artefato" (6 ocorrências)
    negative_control: → pega ">= 183" e "Miri N=0" (4 ocorrências)
  Não adicionar um terceiro campo sem o mesmo critério.
```

## KB-013 — pipefail + `grep -q` = SIGPIPE falso-vermelho (e set -e = falso-verde)

```yaml
id: KB-013
title: Gates de shell que morrem cedo mentem nas duas direções
symptom: |
  lumyx-e2e.sh reportou 19-21 FAILs com a suíte cargo 100% verde; noutra
  rodada, morreu na Phase 1 com exit 0 aparente (mascarado por "| tail").
root_cause: |
  (a) set -e mata o script na primeira atribuição var=$(cmd) que falha —
      o contrato do script é "contar falhas e reportar no fim"; morte
      silenciosa + pipe no chamador = FALSO-VERDE.
  (b) pipefail + `cmd | grep -q`: grep fecha o pipe no primeiro match; cmd
      leva SIGPIPE (141); pipeline "falha" mesmo com o gate satisfeito =
      FALSO-VERMELHO em qualquer crate com saída longa após o match.
  (c) grep -P (PCRE) não existe no BSD grep do macOS → extração vazia.
rule: |
  Scripts de gate usam `set -u` apenas. Pipelines terminam no comando cujo
  status É o gate. Extrações usam sed -E (portável). O exit code do script
  é a ÚNICA fonte de verdade — nunca ler o veredicto por pipe.
first_seen:   2026-07-09
status:       permanent
```

## KB-014 — Hex sem aspas em emissor de JSON manual

```yaml
id: KB-014
title: format!("{:#018x}") direto em JSON produz documento inválido
symptom: |
  show_report.json rejeitado por json.load ("hash":0x2fb1... não é JSON).
  3 emissores tinham o mesmo bug: ReplayManifest::to_json,
  ShowInfo::to_json (led-player), Provenance::to_json (led-core).
root_cause: |
  JSON não tem literais hex. Emissores de JSON escritos à mão com format!
  não passam por nenhum validador — o teste unitário checava substrings
  ("\"hash\":") que também casavam com o formato inválido.
rule: |
  Todo valor hex em JSON manual é string com aspas: "hash":"0x...".
  Teste de emissor JSON deve validar parseabilidade real (o gate P10d faz
  json.load de verdade — foi ele que pegou) ou, no mínimo, assertar o
  padrão com aspas: contains("\"hash\":\"0x").
first_seen:   2026-07-09
status:       permanent
```

## KB-015 — Variantes de controlo negativo com target partilhado: o mesmo binário N vezes

```yaml
id: KB-015
title: Mutações compiladas num CARGO_TARGET_DIR partilhado reutilizam o binário — o controlo negativo fica vazio
symptom: |
  N variantes (linha de base + mutações) dão o MESMO resultado, ou o mesmo sha256 de binário,
  e a mutação «não mata nada». Parece um teste fraco; é a mutação que nunca foi compilada.
occurrences: |
  1) 2026-11-26, DR-6 (`miri (seqlock)`): ronda 1 inválida — o cargo reutilizou o binário da linha de
     base e as mutações não recompilaram (~/lumyx-evidence/2026-11-26-dr6-miri-seqlock/negctl/run.sh:25,
     INVALIDA-ronda1-target-partilhado/LEIA.txt).
  2) 2026-11-27, TD-038: a 1.ª compilação das 5 variantes deu o MESMO binário nas 5; descartada
     (docs/evidence/td-038-barreira-de-arranque-2026-11-27.md:66-68, bins-invalido-reaproveitado.txt).
root_cause: |
  Cópias por `git archive` partilham o target; o fingerprint do cargo (mtime/caminho) não vê a
  mutação como mudança, e o binário antigo corre outra vez.
rule: |
  Cada variante compila no SEU target (CARGO_TARGET_DIR próprio, ou `cargo clean -p <crate>` + `touch`
  entre variantes — R5.8 da skill Gauntlet; .claude/agents/lumyx-falsifier.md:7). O sha256 do binário
  de cada variante é registado e TEM de ser distinto; binários iguais invalidam a ronda.
first_seen:   2026-11-26
status:       permanent
```

## KB-016 — Uma entrada inválida num clippy.toml de segurança é ignorada: a proibição não existe e o clippy passa

```yaml
id: KB-016
title: O clippy ignora uma entrada do clippy.toml que não resolve — exit 0, sem aviso; a lista proibida fica mais curta sem ninguém saber
symptom: |
  Um `disallowed-types`/`disallowed-methods` com um caminho errado (tipo renomeado, fn não re-exportada na raiz,
  erro de escrita) não proíbe nada, e `cargo clippy -- -D warnings` sai com 0.
occurrences: |
  1) 2026-12-05, TD-040 F8 (accept v4). Sonda isolada, clippy 0.1.96: `prot::Nope::abrir` → exit 0 e nenhum aviso
     (~/lumyx-evidence/2026-12-04-td040/F8/sonda/out-caminho-invalido.log).
  2) No led-daemon-bin, `led_protocols::poll_conflicts` (a fn só existe em `led_protocols::artnet::`) deu um
     `warning: … does not refer to a reachable function`. É só aviso: não reprova com -D warnings.
  3) 2026-12-06, TD-040 F10: o clippy muda com o `stable` da CI. No 1.100.1, um `use std::net::{A, B}` com chavetas
     deixou de disparar o `disallowed_types` (um `use` simples continua), e 5 `expect` postos nesses `use` ficaram por
     cumprir (CI do #79, run 47589864386). Local estava em 1.96: o verde local não via a mudança.
root_cause: |
  O clippy resolve os caminhos da configuração sem falhar quando não encontra o item. Conforme a forma do caminho,
  avisa ou cala-se, e em nenhum caso o aviso conta para o `-D warnings`.
rule: |
  Cada entrada de um clippy.toml de segurança precisa de um controlo negativo que prove que dispara (N-cobertura):
  uma sentinela, numa cópia, usa cada entrada uma vez, e cada caminho tem de aparecer num
  `error: use of a disallowed …`. O `allow-invalid = true` só se usa em caminhos de crates de que o crate não depende,
  e um gate verifica isso (TD-040: output::tests::os_lints_de_saida_so_cedem_nos_pontos_autorizados).
  Como o comportamento do lint depende da versão do clippy, a N-cobertura e as formas conhecidas correm EM CADA CI
  (scripts/gates/td040_clippy_canarios.sh), não só no dia em que o clippy.toml foi escrito. Um `expect` vai no item que
  usa o tipo; num `use` só onde o lint comprovadamente dispara (hoje: o `use` simples do sender.rs). Um `expect` que
  deixe de se cumprir reprova o próprio clippy -D warnings — foi assim que a CI do #79 o viu.
first_seen:   2026-12-05
status:       permanent
```
