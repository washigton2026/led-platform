# TD-027 — o ring buffer SPSC do audio-core sob Miri, com o ci.yml do TD-040 F11 (o tee do Test vai para $RUNNER_TEMP)
git-hash: 43ebc0f
watched: crates/audio-core/src/ring_buffer.rs sha256:66ff27a115ad43f57a8d5a856395a25e8ad45fd251e40d6a22c1ddb62abe682d
watched: .github/workflows/ci.yml sha256:2e77be934284b1f5398273efdd6cab363cd05a5be1ce2ab5caecf74aca552043
source_files: crates/audio-core/src/ring_buffer.rs, .github/workflows/ci.yml
required_test: spsc_stress_no_loss_or_reorder_under_threads
data: 2026-12-06

# PORQUE EXISTE
#
# Regenera a evidência porque o ci.yml mudou: TD-040 F11 (accept v4 adenda 3, ~/lumyx-evidence/2026-12-04-td040/
# accept-v4-adenda-3.md, sha256 e7980bc91fdf5a909dd5a403dbdbe907db40d35c8ff828d3c38b3707d45c0482). No passo Test do job
# `test`, o `tee test-output.txt` passa a escrever em $RUNNER_TEMP, fora da árvore (o ficheiro solto reprovou a guarda
# de árvore limpa dos canários do clippy no run 47645905282). O job `miri (led-triple)` e o passo «Miri — audio-core»
# NÃO mudaram, e o ring_buffer.rs também não (mesmo sha256). A anterior (…-2026-12-06.md, ci.yml 62f3997f…) fica como está.
#
# A execução é LOCAL (macOS x86_64, toolchain fixado nightly-2026-06-02), sobre a árvore 43ebc0f + o diff do F11 com o
# ci.yml acima, e NÃO um run da CI. Mesmo comando do passo da CI, mesmo toolchain, mesmo filtro, MIRIFLAGS=""
# (RUSTFLAGS/CARGO_ENCODED_RUSTFLAGS unset), CARGO_TARGET_DIR no scratchpad.

## 1. Execução — local, ci.yml com o sha256 acima
# rustc 1.98.0-nightly (6bdf43094 2026-06-01) · uname -m x86_64
# cargo +nightly-2026-06-02 miri test -p audio-core --locked --lib 'ring_buffer::tests::' -- --list  → 5 testes, exit 0
# cargo +nightly-2026-06-02 miri test -p audio-core --locked --lib 'ring_buffer::tests::'            → exit 0
# Logs completos: ~/lumyx-evidence/2026-12-04-td040/F11/td027/ (contexto.txt, list.out.txt, run.out.txt, *.exit.txt)

--- prova ---
```
test ring_buffer::tests::pop_exact_returns_false_without_consuming_when_short ... ok
test ring_buffer::tests::push_slice_truncates_when_full ... ok
test ring_buffer::tests::push_then_pop_round_trip ... ok
test ring_buffer::tests::spsc_stress_no_loss_or_reorder_under_threads ... ok
test ring_buffer::tests::wraps_around_correctly_over_many_cycles ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 101 filtered out; finished in 6.14s
```
--- fim da prova ---

## 2. Controlo negativo
Igual ao da evidência de 2026-10-05, §2: PR #22, run 37236379756. A mutação `write.load(Acquire)` →
`Relaxed` dá `Undefined Behavior: Data race detected` no `spsc_stress_no_loss_or_reorder_under_threads`. Esta
mudança não toca no passo Miri nem no ring_buffer.rs. Não foi repetido.

## 3. O que isto NÃO mede
- Não é o runner ubuntu da CI: o primeiro run com este ci.yml confirma ou desmente.
- O `read.load(Acquire)` (ring_buffer.rs:48) não tem controlo negativo próprio.
- Nada em hardware.

## Regenerado na adenda 4 P-a do TD-040 (regra 3 do audit_gate; P6: evidência LOCAL, macOS x86_64, conta como prova
## só depois da CI do PR). O watched .github/workflows/ci.yml mudou (patch 0003; sandbox cc7be80). A região de prova
## acima NÃO foi substituída (é a corrida de 2026-12-06); a re-prova desta fatia fica aqui, fora dela.
# toolchain: rustc 1.98.0-nightly (6bdf43094 2026-06-01) · miri 0.1.0 (6bdf43094f 2026-06-01) · data 2026-12-08
# $ cargo +nightly-2026-06-02 miri test -p audio-core --locked --lib 'ring_buffer::tests::' -- --list   → exit 0
#   ring_buffer::tests::pop_exact_returns_false_without_consuming_when_short: test
#   ring_buffer::tests::push_slice_truncates_when_full: test
#   ring_buffer::tests::push_then_pop_round_trip: test
#   ring_buffer::tests::spsc_stress_no_loss_or_reorder_under_threads: test
#   ring_buffer::tests::wraps_around_correctly_over_many_cycles: test
# $ cargo +nightly-2026-06-02 miri test -p audio-core --locked --lib 'ring_buffer::tests::'   → exit 0
#        Running unittests src/lib.rs (target/miri/x86_64-apple-darwin/debug/deps/audio_core-153012d591ca0a69)
#   test ring_buffer::tests::spsc_stress_no_loss_or_reorder_under_threads ... ok
#   test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 101 filtered out; finished in 6.14s
# RESULTADO: verde LOCAL (5/5 sob Miri, exit 0). CI do PR: NOT_MEASURED.
# Logs: ~/lumyx-evidence/2026-12-08-td040-adenda4-ronda2/C-TD027-miri-list.log (sha256 7e4a5ab95caa0af9e7850b41c86259d7c013cd06965844429af45088a96e75dc) e
#   C-TD027-miri.log (sha256 b5b74afce918eb92646531c6bcb980239422bfe972ff8100dceb1e8bb72a5cfa).

## Regenerado na adenda 5 P-b do TD-040 (regra 3 do audit_gate; P6: evidência LOCAL, macOS x86_64, conta como prova
## só depois da CI do PR). Os watched .github/workflows/ci.yml (N_GATE 38→39) mudaram (patches-v3 0001/0002; sandbox d62c95f, b1ca988; árvore 9d2f0b88).
## A região de prova acima NÃO foi substituída; a re-prova desta fatia fica aqui, fora dela.
# toolchain: rustc 1.98.0-nightly (6bdf43094 2026-06-01) · miri 0.1.0 (6bdf43094f 2026-06-01) · data 2026-12-10
# $ cargo +nightly-2026-06-02 miri test -p audio-core --locked --lib 'ring_buffer::tests::' -- --list   → exit 0
#   ring_buffer::tests::pop_exact_returns_false_without_consuming_when_short: test
#   ring_buffer::tests::push_slice_truncates_when_full: test
#   ring_buffer::tests::push_then_pop_round_trip: test
#   ring_buffer::tests::spsc_stress_no_loss_or_reorder_under_threads: test
#   ring_buffer::tests::wraps_around_correctly_over_many_cycles: test
# $ cargo +nightly-2026-06-02 miri test -p audio-core --locked --lib 'ring_buffer::tests::'   → exit 0
#   Running unittests src/lib.rs (target/miri/x86_64-apple-darwin/debug/deps/audio_core-153012d591ca0a69)
#   test ring_buffer::tests::spsc_stress_no_loss_or_reorder_under_threads ... ok
#   test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 101 filtered out; finished in 6.14s
# RESULTADO: verde LOCAL (5/5 sob Miri, exit 0). CI do PR: NOT_MEASURED.
# Logs: ~/lumyx-evidence/2026-12-10-td040-adenda5/mac/P3-TD027-miri-list.log (sha256 65d30418cb6b7b9d0ac250b3465f5061917aeda4aa44b4e82760f5caecdbb33f) e
#   P3-TD027-miri.log (sha256 f9960bff493a11a7636d4be0471cc0e624ca6768be9c7b41dbc391da23772928).
