# TD-040 — a fronteira do ADR-0005 passa para o ponto de efeito: a saída só abre com uma SaidaAutorizada
git-hash: 504d1db
watched: crates/led-hal/src/network_guard.rs sha256:8545f8c75df956606d9d389f99943ad8832fd01e7b609fc7592340de48b2df92
watched: crates/led-hal/src/saida_autorizada.rs sha256:bf7fb41069a4f36c4fa2293a55e76378a0c4b5c5f4bdd68d6e1c0952ae488c6f
watched: crates/led-daemon-bin/src/output.rs sha256:593f4fbf0088dc2f615854e643f7d2aaf22d622a2340fd2d801cc161440c2921
watched: crates/led-daemon-bin/src/stage.rs sha256:a05b5f6e8041777c279f855cf55c298c81af2b269be1f42337f7d5f2099064a2
watched: crates/led-daemon-bin/src/run.rs sha256:c7b30304a5d690ae4342cba6712a53ac580c8f1a7eef2cab425384169ac8d720
watched: crates/led-daemon-bin/src/preflight.rs sha256:924541893f2f8085708cf01fbe148879ca8949cb66f35f1ef16989f7e026303d
source_files: crates/led-hal/src/network_guard.rs, crates/led-hal/src/saida_autorizada.rs, crates/led-daemon-bin/src/output.rs, crates/led-daemon-bin/src/stage.rs, crates/led-daemon-bin/src/run.rs, crates/led-daemon-bin/src/preflight.rs
required_test: a_saida_so_abre_os_alvos_que_a_prova_cobre
data: 2026-12-04

# PORQUE EXISTE
#
# TD-040 (K8–K11 da ronda 8d do falsificador do TD-029): esvaziar o argumento do pré-voo deixava o show armar e tocar
# sobre WiFi ativo, com o gate verde (macOS r8d; Linux #77). Decisão A do TD-029: a correção é de FRONTEIRA, não de teste.
# Accept v2 ~/lumyx-evidence/2026-12-04-td040/accept-v2.md (sha256 3667955ae456ba126d78c604889dfd700e9ea7b2db6fcb8ebcea31048163e76c)
# e plano ~/lumyx-evidence/2026-12-04-td040/plano.md (sha256 96e3d09df5f7d2c5296c815db15678ec322baf6e5ebef24511a855c38518c1ce),
# aprovados pelo proprietário a 2026-12-04 com P1–P6 (APROVACAO.md, sha256 cd971bca…050d).
#
# Commits (ramo fix/td-040-saida-autorizada, base 8016111):
#   fd700da F1 — led-hal: SaidaAutorizada, autorizar/autorizar_com_override, so_loopback, sonda injetável, AssumeNoWifi movido.
#   f32f032 F2 — &WifiBlockGuard concreto no pré-voo e no run.rs; guardas falsas → sonda injetada; G1 da adenda 2 → P2.
#   504d1db F3 — OutputManager::open(cfg, &prova) com cobertura antes de qualquer socket; preparar → pré-voo → abrir;
#                P5 (network_ok = há prova); D1 alterada (Q4); hwcheck com a opção (a).
#
# Evidência LOCAL (P6): macOS x86_64, rustc 1.96.0, um CARGO_TARGET_DIR por corrida. Conta como prova só depois da CI do PR.

## 1. A prova — required_test, gates da F3 sobre a árvore de 504d1db (~/lumyx-evidence/2026-12-04-td040/F3/gates/test.log)
#    3 protocolos × 3 saídas (1 alvo, 2 alvos, mista loopback+rede) × 5 provas (vazia, subconjunto, igual,
#    superconjunto, disjunta) = 45 casos, esperado escrito à mão: só «igual» e «superconjunto» abrem.

--- prova ---
```
     Running unittests src/lib.rs (<target>/debug/deps/led_daemon_bin-1de21e52f0e48257)
test output::tests::a_saida_so_abre_os_alvos_que_a_prova_cobre ... ok
test result: ok. 119 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.74s
```
--- fim da prova ---

## 2. Gates por fatia (local; cada pasta com SHA256SUMS)
#   F0 (8016111, linha de base): 110 bins · 1263/0/10 · N 1273 · clippy host+win 0 · audit 0 Critical · 36/36.
#   F1 (fd700da): 1271/0/10 · N 1281 (= 1273 + 8 testes do led-hal) · clippy 0/0 · audit 0 · 36/36.
#   F2 (f32f032): 1270/0/10 · N 1280 (= 1281 − 3 estruturais G1 da adenda 2 + 2 estruturais TD-040) · 0/0 · 0 · 36/36.
#   F3 (504d1db): 1273/0/10 · N 1283 (= 1280 + 3: required_test, estrutural Q5, coerência P5; 2 renomeados pela D1).
#   Listas teste a teste: F2/aritmetica-lista.diff, F3/aritmetica-lista.diff.

## 3. Controlo negativo, por fatia (cópia git archive do commit, target por variante, binários com sha distinto)
#   F1 (fd700da), 9/9 batem: C0 verde · prova fabricada no run.rs → E0451 · PermissiveGuard.autorizar → E0599 ·
#     derive Clone → estrutural · so_loopback com any → tabela · emitir com ProbeFailed sem flag → tabela ·
#     emitir com WifiActive+flag → tabela · fonte injetada no run.rs → estrutural do workspace · token fora do parser
#     → estrutural do workspace. 7 binários led_hal, 7 sha distintos.
#   F2 (f32f032), 6/6 batem: C0 · FM1 (main.rs passa &PermissiveGuard) → E0308 · G1M → E0308 · G1L → E0308 ·
#     Box<dyn NetworkGuard> reintroduzido → estrutural P2 · fonte injetada no run() → 2 estruturais.
#   F3 (504d1db), 8/8 batem: C0 · sem cobertura → required_test + estrutural · cobertura depois do construtor →
#     estrutural Q5 · SacnDevice::unicast no run.rs → estrutural Q5 · palco aberto sem prova → E0061 (1.ª tentativa
#     inválida por âncora não única, registada; repetida com âncora única) · prova fabricada → E0451 · D1 revertida →
#     5 testes · prova emitida com WifiActive → 10 testes (coerência P5 incluída). 12 binários, 12 sha distintos.
#   Resultados: ~/lumyx-evidence/2026-12-04-td040/F{1,2,3}/neg/resultado.json.
#   As formas K8–K11 REEXPRESSAS sobre o código novo são do falsificador (F5), não do builder.

## 4. Comportamento novo (declarado)
#   - Um load sem pré-voo (sem integridade afirmada ou sem autoplay) já não abre o palco: o status mostra outputs [].
#     O oráculo do fio dos testes IPC passou a exigir outputs [] depois de uma recusa (mais forte que «0 quadros»).
#   - O caminho IPC escreve `output_open` com a origem da prova e a sonda (antes não escrevia).
#   - D1 alterada (Q4): plataforma sem sonda com alvos de rede bloqueia; com --assume-no-wifi, origem Override.
#   - lumyx-hwcheck (P3): recusa medir sobre WiFi até ao TD-041.

## 5. O que isto NÃO prova
#   - Não é a CI (Linux/Windows) nem o falsificador (F5). Não é hardware: nenhum show num rig real. NOT_MEASURED.
#   - Os construtores do led-protocols/led-player continuam chamáveis por outros crates; o confinamento é estrutural e
#     só no led-daemon-bin (Q5; a partir do F6, sobre primitivas DERIVADAS — §6). O led-player e o hwcheck com flag de medição são o TD-041.
#   - Classe (b) (quem edita o led-hal) continua review_required.
#   - Ocorrência local fora do âmbito: custo_do_fanout contou 0.01 alocações/frame sob carga (TD-DRAFT,
#     ~/lumyx-evidence/2026-12-04-td040/F2/ocorrencia-fanout/, sha256 71af0c7a…9c1d); 20/20 verde sem carga.

## 6. F6 — o estrutural Q5 passa a derivar as primitivas (accept v3, sha256 cf998c2b…a14f)
#   Porquê: o falsificador F5.2 (sobre 2c3e5b6) achou o P2 DENTRO da classe (a): um blackout de boa-fé abria um
#   `led_protocols::DdpBackend` fora do `OutputManager::open`, com o gate verde, porque a lista à mão tinha 4 nomes
#   (~/lumyx-evidence/2026-12-04-td040/F5/STOP.md, sha256 ed41fd5b…2b35).
#   O quê (só no módulo de testes do output.rs; a produção não muda):
#     - ponto fixo sobre o fonte de produção do led-protocols e do led-player (lib): item público que menciona um tipo
#       de socket (UdpSocket, TcpStream, TcpListener, socket2) ou outra primitiva é primitiva; um trait do crate é
#       primitiva se uma primitiva o implementa. Derivadas hoje (14): ArtNetDevice, DdpBackend, DdpDevice, DdpOutput,
#       ParallelSender, ProtocolBackend, RouteEntry, RouterDevice, SacnBackend, SacnDevice, UniverseState, bind_sender,
#       discover_controllers, poll_conflicts (~/lumyx-evidence/2026-12-04-td040/F6/estrutural/out.log);
#     - o uso no daemon é lido também dentro das macros (a P1 da F5: `vec![…]`) e nos `use`;
#     - exceção nomeada: `ArtPollPresence::probe` → `led_protocols::discover_controllers` (descoberta ArtPoll do
#       pré-voo, fora do âmbito pela accept-v2 §3.3), além do ArtPoll do hwcheck que já existia;
#     - piso anti-vácuo: os 4 nomes antigos + DdpBackend, SacnBackend, RouterDevice, ParallelSender, ProtocolBackend,
#       bind_sender e DdpOutput têm de ser derivados; funções puras (build/parse de pacotes) não.
#   Controlo negativo (cópia git archive 2c3e5b6 + f6.diff sha256 0ef12785…b31c, target por variante, 6 binários com
#   sha distinto; ~/lumyx-evidence/2026-12-04-td040/F6/neg): N1 o P2 exato → panicked · N2 primitiva nova fictícia no
#   led-protocols usada no run.rs → panicked, sem tocar no teste · N3 a P1 → panicked · N4 semente vazia → piso
#   vermelho · C0 antes e depois verde. 0 `error[E` nos vermelhos.
#   Não prova: o P2 no fio sob a regra «só loopback» (o ramo sem prova só existe com um alvo de rede; NOT_MEASURED);
#   a ronda final do falsificador (por correr); CI do PR do commit F6 (depois do push).
