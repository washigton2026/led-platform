# TD-027 — o ring buffer SPSC do audio-core sob Miri, com o ci.yml do D11 (job windows bloqueante) no ramo ci/d11-windows-bloqueante
git-hash: 002c3f1
watched: crates/audio-core/src/ring_buffer.rs sha256:66ff27a115ad43f57a8d5a856395a25e8ad45fd251e40d6a22c1ddb62abe682d
watched: .github/workflows/ci.yml sha256:0fab03dfee49fa42e2042f3fcb5af623cad07fe790f01ff29263f59e4a6c4036
source_files: crates/audio-core/src/ring_buffer.rs, .github/workflows/ci.yml
required_test: spsc_stress_no_loss_or_reorder_under_threads
data: 2026-11-28

# PORQUE EXISTE
#
# Regenera a evidência porque o ci.yml mudou: D11 (accept ~/lumyx-evidence/2026-11-28-d11/accept-v2.md, sha256
# d766157faf1cc9b71ce558e45a7bacd4271b269e1feccef2a0fe1e33c4437f37). O job windows perde o continue-on-error, passa a
# chamar-se «test (windows-2025)» com runs-on: windows-2025, e o cabeçalho (linhas 3–6) é reescrito. O job
# `miri (led-triple)` e o passo «Miri — audio-core» NÃO mudaram, e o ring_buffer.rs também não (mesmo sha256 das
# evidências anteriores). A anterior (…-2026-11-27.md, ci.yml 5e0d070d…) fica como está.
#
# A execução é LOCAL (macOS x86_64, toolchain fixado nightly-2026-06-02), sobre a árvore 002c3f1 com o ci.yml acima,
# e NÃO um run da CI. É o mesmo comando do passo da CI, com o mesmo toolchain, o mesmo filtro e MIRIFLAGS=""
# (RUSTFLAGS/CARGO_ENCODED_RUSTFLAGS unset).

## 1. Execução — local, ci.yml com o sha256 acima
# rustc 1.98.0-nightly (6bdf43094 2026-06-01) · uname -m x86_64
# cargo +nightly-2026-06-02 miri test -p audio-core --locked --lib 'ring_buffer::tests::' -- --list  → 5 testes, exit 0
# cargo +nightly-2026-06-02 miri test -p audio-core --locked --lib 'ring_buffer::tests::'            → exit 0
# Logs completos: ~/lumyx-evidence/2026-11-28-d11/td027-regen/ (contexto.txt, list.out.txt, run.out.txt, *.exit.txt)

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
