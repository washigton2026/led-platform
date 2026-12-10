# TD-037 — o audit_gate passa a reprovar td_id duplicado (regra 7)
git-hash: b4c3b7a
watched: scripts/audit_gate.py sha256:dae64170e05e8e35d9d4ee442b1390c34af87b94b3162d9bb0494c9c9004b1d3
watched: tests/test_audit_gate.py sha256:42e8ce69e4656c51621cee8bab855ec89fb975a3aa37e8562314fcbc20afbbef
data: 2026-11-26

# PORQUE EXISTE
#
# O merge 8e64f68 (origin/main com o #64 em fix/td-035-fanout-tempo) deixou dois blocos td_id TD-035
# no ledger e o hook do pre-commit deu «34 TD entries … 0 Critical». A regra 7 (Gate.duplicados)
# corre sobre todas as entradas antes das verificações por TD e torna Critical cada td_id com mais de
# uma entrada, seja qual for o status. A fixture tests/fixtures/ledger_td_id_duplicado.md reproduz a
# forma real (open + pending-verification com o mesmo id); cada entrada sozinha passa.
# Regenerada por ~/lumyx-evidence/2026-11-26-td037/regenerar-evidencias-gate.py.

## 1. Gate novo — python3 -I tests/test_audit_gate.py (run real, no repo), exit 0
--- prova ---
test test_extract_passed_count ... ok
test test_evidence_git_hash ... ok
test test_gate_rejects_bad_ledger_a_no_evidence ... ok
test test_gate_rejects_bad_ledger_b_zero_passed ... ok
test test_gate_rejects_bad_ledger_c_empty_negative_control ... ok
test test_gate_rejects_full_bad_ledger_exit_1 ... ok
test test_pending_verification_within_deadline_is_ok ... ok
test test_pending_verification_past_deadline_is_critical ... ok
test test_pending_verification_malformed_review_by_is_critical ... ok
test test_open_and_wontfix_are_visible_not_ok ... ok
test test_r41_evidencia_valida_passa ... ok
test test_r41_vigiado_alterado_sem_evidencia_nova_e_stale ... ok
test test_r41_alterado_com_evidencia_regenerada_no_mesmo_commit_e_verde ... ok
test test_r41_vigiado_inexistente_e_critical_nao_verificavel ... ok
test test_r41_source_file_sem_watched_e_critical ... ok
test test_r41_ci_yml_e_declaravel ... ok
test test_r41_td028_historia_sem_mudanca_de_conteudo_e_verde ... ok
test test_r41_td026_clone_raso_igual_a_completo ... ok
test test_r41_vigiado_ilegivel_ou_diretorio_e_critical ... ok
test test_r41_vigiado_extra_alem_dos_source_files_tambem_e_julgado ... ok
test test_r41_pins_nao_confiaveis_sao_critical ... ok
test test_r41_ronda2_symlink_para_fora_do_workspace_e_critical ... ok
test test_r41_sem_regiao_de_prova_e_critical ... ok
test test_r41_duas_regioes_ou_marcadores_trocados_e_critical ... ok
test test_r41_ok_fora_da_prova_nao_conta ... ok
test test_r41_failed_do_teste_dentro_da_prova_e_vermelho ... ok
test test_r41_resumo_n_maior_que_zero_dentro_da_prova ... ok
test test_r41_linhas_que_nao_sao_resultado_nao_provam ... ok
test test_r41_formatos_estruturados_aceites ... ok
test test_r41_harness_estrito ... ok
test test_r41_nome_com_metacaracteres_e_literal ... ok
test test_r41_watched_dentro_de_html_multilinha_nao_fixa ... ok
test test_r41_ronda4_exigencias_da_regiao_cada_uma_com_a_sua_assercao ... ok
test test_td_id_duplicado_e_critical ... ok
test test_td_id_distintos_nao_disparam_a_regra ... ok
test test_gate_accepts_good_ledger ... ok
test_audit_gate: 36 passed; 0 failed
--- fim da prova ---

## 2. Controlo negativo — os mesmos testes contra o audit_gate.py de b4c3b7a (cópia por git archive), exit 1
# test_td_id_duplicado_e_critical reprova (o gate antigo aceita o duplicado); o controlo
# test_td_id_distintos_nao_disparam_a_regra passa nos dois gates (a regra só reage à colisão).
NEG: test test_td_id_duplicado_e_critical ... FAILED
NEG: test test_td_id_distintos_nao_disparam_a_regra ... ok
NEG: test_audit_gate: 34 passed; 2 failed
NEG: GATE BROKEN: td_id duplicado passou (exit 0): []

## 3. CI do PR #67 @ 7191494 — run 45986300010, lida no log job a job (2026-11-27)
# Leitura completa (8 jobs, todos success) em ~/lumyx-evidence/2026-11-26-td037/ci-7191494/:
# TABELA.txt sha256:6ba656e73e590e09f4a7e129cabc4915aaec39009c0c111d9d79360944e2a833
# SHA256SUMS sha256:bfde02c3d193b3fa0024e7a2aaeafe6d5c1cf7a80bf3933ff2011331b85c312f
# Linhas citadas do log (prefixo CI: <job_id> L<linha>); fora da região de prova, não contam para o gate.
CI: 140462685770 L52   N_GATE: 36
CI: 140462685770 L844  test test_td_id_duplicado_e_critical ... ok
CI: 140462685770 L846  test test_td_id_distintos_nao_disparam_a_regra ... ok
CI: 140462685770 L904  test_audit_gate: 36 passed; 0 failed
CI: 140462685770 L905  gate-suite: exit 0 · 36 passed · 0 failed · esperados 36
CI: 140462685726 L249  ✅ [OK]      TD-037: pending-verification (valid)
CI: 140462685726 L257  Result: 0 Critical, 0 Warning, 23 OK · 11 open · 2 wontfix

## Regenerado na adenda 4 P-a do TD-040 (regra 3 do audit_gate; P6: evidência LOCAL, macOS x86_64, conta como prova
## só depois da CI do PR). Os watched audit_gate.py e test_audit_gate.py mudaram (patch 0003; sandbox cc7be80). A região
## de prova acima NÃO foi substituída; a re-prova desta fatia fica aqui, fora dela.
# Python 3.14.7 · data 2026-12-08 · corrida com as 4 evidências (5 TD) desta fatia já atualizadas (antes delas: 37/38, só
#   test_gate_accepts_good_ledger falhava — o ledger real com 5 Critical stale)
# $ python3 -I tests/test_audit_gate.py   → exit 0
#   test test_td_id_duplicado_e_critical ... ok
#   test test_gate_accepts_good_ledger ... ok
#   Tests: 38 passed, 0 failed
# RESULTADO: verde LOCAL (38/38, exit 0). CI do PR: NOT_MEASURED.
# Log: ~/lumyx-evidence/2026-12-08-td040-adenda4-ronda2/C1-test_audit_gate.log (sha256 895ceebda262ced1bbf80f455ac51a97d5ec673923351b07b77c1cdd38e969e2).

## Regenerado na adenda 5 P-b do TD-040 (regra 3 do audit_gate; P6: evidência LOCAL, macOS x86_64, conta como prova
## só depois da CI do PR). Os watched scripts/audit_gate.py e tests/test_audit_gate.py mudaram (patches-v3 0001/0002; sandbox d62c95f, b1ca988; árvore 9d2f0b88).
## A região de prova acima NÃO foi substituída; a re-prova desta fatia fica aqui, fora dela.
# Python 3.14.7 · data 2026-12-10 · corrida com as 3 evidências (4 TD) desta fatia já atualizadas (antes delas: 38/39, só
#   test_gate_accepts_good_ledger falhava — o ledger real com 4 Critical stale: TD-026, 027, 028, 037)
# $ python3 -I tests/test_audit_gate.py   → exit 0
#   test test_td_id_duplicado_e_critical ... ok
#   test test_required_test_com_caminho_completo_nao_aceita_homonimo ... ok
#   test test_gate_accepts_good_ledger ... ok
#   test_audit_gate: 39 passed; 0 failed
# RESULTADO: verde LOCAL (39/39, exit 0). CI do PR: NOT_MEASURED.
# Log: ~/lumyx-evidence/2026-12-10-td040-adenda5/mac/P3-gate-suite-DEPOIS.log (sha256 5d85e8efa6e0d6aa36b31eb89bf36fe87f0b6c77fdcf56e814259a60d3c12cb7).
