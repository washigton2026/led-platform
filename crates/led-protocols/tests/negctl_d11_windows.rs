// [NEG-CTL] D11 — NÃO FAZER MERGE. Só compila no Windows: prova que o job `test (windows-2025)` é bloqueante.
// Accept: ~/lumyx-evidence/2026-11-28-d11/accept-v2.md, §4. Em unix este binário corre 0 testes.
#[cfg(windows)]
#[test]
fn negctl_d11_falha_so_no_windows() {
    panic!("NEG-CTL D11: falha intencional só no Windows");
}
