# TD-040 — a fronteira do ADR-0005 passa para o ponto de efeito: a saída só abre com uma SaidaAutorizada
git-hash: 504d1db
watched: crates/led-hal/src/network_guard.rs sha256:8545f8c75df956606d9d389f99943ad8832fd01e7b609fc7592340de48b2df92
watched: crates/led-hal/src/saida_autorizada.rs sha256:bf7fb41069a4f36c4fa2293a55e76378a0c4b5c5f4bdd68d6e1c0952ae488c6f
watched: crates/led-daemon-bin/src/output.rs sha256:19af620fd74f0603882451771dcda2a2b0eaeb7b0d0117af548b0361a2f13025
watched: crates/led-daemon-bin/src/stage.rs sha256:e94a80c1a0af677c744193815f5388e59c810b37b35bbb84c87da36903f2e498
watched: crates/led-daemon-bin/src/run.rs sha256:03f3ee700169ba9c7c728d2b78b48517b883b4d6effdabfc09286051c86664ec
watched: crates/led-daemon-bin/src/preflight.rs sha256:19e3ed6cff3ccf5adffda04b50db6eb4e0e10207c12912397ae1bdca3d5bb166
watched: crates/led-daemon-bin/clippy.toml sha256:6318bddc784883492dfe1b4e61bc0aeae36a097622c7c7d243e25610f61f19ab
watched: crates/led-protocols/clippy.toml sha256:0995af2d1ba7fe494bd1a660e4bc5a07308807c8361f6c8e620afd1f5085c177
source_files: crates/led-hal/src/network_guard.rs, crates/led-hal/src/saida_autorizada.rs, crates/led-daemon-bin/src/output.rs, crates/led-daemon-bin/src/stage.rs, crates/led-daemon-bin/src/run.rs, crates/led-daemon-bin/src/preflight.rs, crates/led-daemon-bin/clippy.toml, crates/led-protocols/clippy.toml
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

## 7. F8 — a classe fecha por ARQUITETURA: lints do clippy (accept v4, sha256 8ae9e3be…57c3)
#   Porquê: a ronda final do falsificador (F7, sobre 4e028cb) achou o P2b DENTRO da classe (a). Era um
#   `std::net::UdpSocket::bind` dentro de `thread_local!{}`, que o estrutural syn não via. Gate verde, 1273/0/10
#   (~/lumyx-evidence/2026-12-04-td040/F7/STOP.md, sha256 6596659a…e534). Decisões do proprietário (2026-12-05):
#   opção 1 (arquitetura), SEM nova ronda do falsificador, e a prova é um conjunto fixo de controlos negativos.
#   O quê:
#     - crates/led-daemon-bin/clippy.toml:
#       - disallowed-types: std::net::{UdpSocket, TcpStream, TcpListener}; tokio::net::* e socket2::Socket, com
#         allow-invalid; as 10 primitivas do led-protocols; led_player::DdpOutput;
#       - disallowed-methods: bind/connect/send/send_to do std; bind_sender, discover_controllers, poll_conflicts; e
#         TODAS as fns associadas sem self das primitivas (o alias `pub type X = T` só é apanhado pelo construtor).
#     - crates/led-protocols/clippy.toml: os sockets do std e do tokio. Há 26 `#[expect]` por item (use, struct,
#       construtor, envio), de modo que uma primitiva nova, mesmo com o tipo renomeado, exige um expect novo.
#     - Níveis:
#       - `#![deny]` nas raízes (as duas libs e o lumyx-hwcheck);
#       - `#![forbid]` nos bins sem socket;
#       - `#![cfg_attr(not(test), forbid)]` nos 15 módulos sem ponto autorizado;
#       - testes unitários isentos por um `cfg_attr(test, allow)` na raiz da lib; 18 ficheiros de teste de
#         integração com um `#![allow]` cada (recetores em loopback).
#     - Pontos autorizados no daemon:
#       - output.rs `OutputManager::open`;
#       - preflight.rs `ArtPollPresence::probe` (ArtPoll, accept-v2 §3.3);
#       - lumyx-hwcheck `medir_artpoll` (ArtPoll RTT) e `ler_json_info` (HTTP de monitorização). O hwcheck está no
#         TD-041. O `ler_json_info` é um desvio declarado, a rever pelo proprietário.
#     - O gate `output::tests::os_lints_de_saida_so_cedem_nos_pontos_autorizados` exige:
#       - o censo EXATO dos atributos que nomeiam estes lints, ou clippy::style/all/warnings, nos dois crates (71);
#       - sem build.rs, include!, #[path], [lints] ou .clippy.toml;
#       - que os clippy.toml contenham os sockets e toda a API derivada pelo estrutural syn.
#     - O estrutural syn do F6 fica como verificação secundária.
#   Gates (~/lumyx-evidence/2026-12-04-td040/F8/gates):
#     - test exit 0: 110 bins, 1274/0/10 (+1 = o gate novo); o gate listado 1×;
#     - clippy exit 0, host e x86_64-pc-windows-gnu, 0 avisos.
#   Controlo negativo (accept v4 §3): ~/lumyx-evidence/2026-12-04-td040/F8/neg. Cópia git archive 4e028cb + f8.diff
#   (sha256 255a6f1e…6282), um CARGO_TARGET_DIR por variante. Oráculo: exit 101 e `error: use of a disallowed …`
#   numa linha acrescentada pela mutação, 0 error[E (oraculo.txt).
#     - Vermelhos, com os diffs exatos do falsificador: P2 (DdpBackend::new + ProtocolBackend), P2a (`use … as`),
#       P2b (dentro de thread_local!, linhas 331–332), P2c (`<UdpSocket>::bind`), P2d2 (`pub use … as`, apanhado
#       pelo bind_sender), P2e2 (`pub type`, apanhado pelo ArtNetDevice::unicast), P2f (primitiva nova com a
#       semente renomeada, apanhada no próprio led-protocols).
#     - W-P2b: o P2b também fica vermelho no alvo Windows.
#     - N-cobertura: as entradas do clippy.toml são ignoradas em silêncio se não resolverem, por isso uma sentinela
#       usa cada uma. Todas aparecem num error: 41/41 no daemon e 15/15 no led-protocols.
#     - N-gate (panicked at no gate): um allow a mais no output.rs, um allow(clippy::style), uma entrada apagada do
#       clippy.toml.
#     - C0 antes e depois e W-C0 (Windows): exit 0.
#   Não prova:
#     - uma primitiva nova dentro do led-player (o crate fica no TD-041, sem lints; residual declarado);
#     - o led-hal net_time/prometheus (accept-v2 §3.3, não listado);
#     - código gerado fora do crate (proc-macros de terceiros);
#     - um CLIPPY_CONF_DIR ou RUSTFLAGS externos (classe (b));
#     - Linux e Windows reais (só o clippy cruzado); a CI vem depois do push.

## 8. F9 — P5 residual, exceção «só loopback», ADR-0005 Emenda 1 aprovada (accept v4 adenda 1, sha256 2c7fc831…6c54)
#   Porquê: o ledger-keeper da F8 viu que o P5 da F7 (um envio a mais DENTRO do `OutputManager::open`) não estava
#   registado. O F9/STOP.md (sha256 8870259c…7127) mostrou dois factos:
#     - o P5 exato só se ativa por `--espelho`, por isso nenhum teste o pode pôr vermelho;
#     - o sonda_de_rede.rs perde o que testa se passar a loopback.
#   Decisões do proprietário (2026-12-05):
#     - o P5 é residual, dentro do ponto de confiança; output.rs:776 passa a review_required;
#     - a regra «só loopback» tem UMA exceção declarada, o sonda_de_rede.rs (TEST-NET-1);
#     - os 5 `expect` do daemon estão aprovados;
#     - a Emenda 1 está aprovada.
#   O quê (só testes): o required_test passa a só loopback (o caso «mista» → «3 alvos»); os testes de parsing do
#   main.rs passam a 127.0.0.1; o gate `so_o_sonda_de_rede_usa_test_net_1` exige que os fontes .rs do workspace com
#   um endereço TEST-NET-1 sejam EXATAMENTE {tests/sonda_de_rede.rs}. O gate deteta o literal, não o envio.
#   Controlo negativo (~/lumyx-evidence/2026-12-04-td040/F9/neg; cópia git archive b1bfaec + f9-testes.diff, sha256
#   a5c1d129…178a; 4 binários com sha distinto):
#     - NX1: TEST-NET-1 num 2.º ficheiro → panicked;
#     - NX2: o main.rs de volta a 192.0.2.10 → panicked;
#     - C0 antes e depois: verdes.
#   Não prova:
#     - o P5 exato (residual, por decisão do proprietário);
#     - envios para outras gamas não-loopback (sACN multicast → TD-DRAFT);
#     - Linux e Windows reais (só a CI depois do push).

## 9. F10 — clippy 1.100.1: os `expect` saem dos `use`; canários do clippy na CI (accept v4 adenda 2, sha256 59533868…8027)
#   Porquê: a CI do #79 (run 47589864386, ~/lumyx-evidence/2026-12-04-td040/ci-a405548/TABELA.md) reprovou o clippy nos
#   3 SO com rustc 1.100.1: 5 `#[expect(clippy::disallowed_types)]` sobre um `use std::net::{…}` ficaram por cumprir.
#   Local passou ao mesmo stable: rustc 1.100.1 (20ddd0171), clippy 0.1.100 (F10/toolchain/versoes.txt).
#   Medido ANTES de mexer nos expect (F10/sonda, F10/neg, oráculo do F8 sem mudanças):
#     - sonda: todas as formas disparam como no 1.96; a causa é que um `use` com chavetas (`use std::net::{A, B}`) deixou
#       de disparar o lint, e um `use` simples continua a disparar; o uso do tipo é apanhado nos dois casos;
#     - P2, P2a, P2b (thread_local!), P2c, P2d2, P2e2, P2f e W-P2b: vermelhos na linha da mutação; N-cobertura 41/41 e
#       15/15. Nenhuma forma escapou. As variantes correram com `-A unfulfilled_lint_expectations` (desvio declarado
#       na adenda 2: sem ele o cargo pára no led-protocols e o daemon nem é analisado);
#     - C0 com o comando exato: exit 101, as 5 expectations por cumprir (= CI). Com o `-A`: 1 erro a mais, que a CI não
#       chegou a mostrar: `clippy::single_element_loop` no próprio gate (output.rs, um `for` sobre 1 elemento).
#   O quê: os 6 `expect` sobre `use std::net::{…}` (artnet, bind, ddp, device, router, lumyx-hwcheck) saem. Cada uso
#   de socket nesses ficheiros já está num item com `expect` próprio (medido: clippy -D warnings exit 0 sem eles), por
#   isso nenhum `expect` novo e nenhum `allow`. O `use tokio::net::UdpSocket;` do sender.rs (simples) mantém o seu.
#   O censo passa de 71 a 65. O `for` de 1 elemento passa a `let` + `assert!` (mesmo comportamento).
#   Canários na CI: scripts/gates/td040_clippy_canarios.sh + scripts/gates/td040_canarios/*.patch, passo novo no job
#   `test` (Linux): cada forma tem de reprovar numa linha do patch, cada entrada do clippy.toml tem de ser nomeada, a
#   árvore é reposta.
#   Gates (F10/gates, macOS x86_64, 1.100.1): test exit 0, 110 bins, 1275/0/10 (= F9); clippy -D warnings 0 no host e
#   em x86_64-pc-windows-gnu.
#   N-gate do censo (F10/ng; cópia git archive a405548 + o diff da árvore): NG0 ok; NG1 allow a mais, NG2
#   allow(clippy::style), NG3 entrada apagada do clippy.toml, NG4 o expect reposto num `use std::net::{` → panicked.
#   Não prova: um clippy futuro (é o que os canários vigiam, só em Linux); macOS e Windows na CI até ao push.
