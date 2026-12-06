# TD-027 — o ring buffer SPSC do audio-core sob Miri, com o ci.yml do TD-040 F10 (passo «canários do clippy»)
git-hash: a405548
watched: crates/audio-core/src/ring_buffer.rs sha256:66ff27a115ad43f57a8d5a856395a25e8ad45fd251e40d6a22c1ddb62abe682d
watched: .github/workflows/ci.yml sha256:62f3997fc671b31d5fb60df1339a358b34a7e81c14704a868ffcdef856b9dbf1
source_files: crates/audio-core/src/ring_buffer.rs, .github/workflows/ci.yml
required_test: spsc_stress_no_loss_or_reorder_under_threads
data: 2026-12-06

# PORQUE EXISTE
#
# Regenera a evidência porque o ci.yml mudou: TD-040 F10 (accept v4 adenda 2, ~/lumyx-evidence/2026-12-04-td040/
# accept-v4-adenda-2.md, sha256 59533868291352572c616c0905e245cb7edcd97205ce17437b00ea06d41d8027). O job `test` ganha
# o passo «Clippy — canários do TD-040» (só Linux). O job `miri (led-triple)` e o passo «Miri — audio-core» NÃO
# mudaram, e o ring_buffer.rs também não (mesmo sha256). A anterior (…-2026-11-28.md, ci.yml 0fab03df…) fica como está.
#
# A execução é LOCAL (macOS x86_64, toolchain fixado nightly-2026-06-02), sobre a árvore a405548 + o diff do F10 com o
# ci.yml acima, e NÃO um run da CI. Mesmo comando do passo da CI, mesmo toolchain, mesmo filtro, MIRIFLAGS=""
# (RUSTFLAGS/CARGO_ENCODED_RUSTFLAGS unset), CARGO_TARGET_DIR no scratchpad.

## 1. Execução — local, ci.yml com o sha256 acima
# rustc 1.98.0-nightly (6bdf43094 2026-06-01) · uname -m x86_64
# cargo +nightly-2026-06-02 miri test -p audio-core --locked --lib 'ring_buffer::tests::' -- --list  → 5 testes, exit 0
# cargo +nightly-2026-06-02 miri test -p audio-core --locked --lib 'ring_buffer::tests::'            → exit 0
# Logs completos: ~/lumyx-evidence/2026-12-04-td040/F10/td027/ (contexto.txt, list.out.txt, run.out.txt, *.exit.txt)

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
