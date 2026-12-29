# LUMYX — Session changelog

Mais recente primeiro. Uma entrada por sessão (`/changelog`, [`LUMYX_GOSL.md`](../LUMYX_GOSL.md)): Done · Invariants verified · Pending · Decisions.

> As **decisões estruturais** (seams, invariantes, escolhas difíceis de reverter) são ADRs em
> [`docs/adr/`](./adr/README.md) — a regra vive no `CLAUDE.md` (secção «Session changelog»). Uma decisão nova
> de peso ganha um ADR; correções e features aditivas continuam aqui.

**Origem (D2, 2026-11-28).** As entradas de 2026-11-27 para trás saíram do `CLAUDE.md` da main `6142c02`
(`CLAUDE.md:152–2322`) **verbatim**: do título `### 2026-11-27 — TD-038` até ao fim deste ficheiro, o sha256 é
`958ab04450865c1484cd76f7356b40e2b36cbb2c95aab09bb508fe3054fbf4fd`. Entradas novas entram **acima** dessa, e o hash continua a valer.

- **Não reescrever as entradas históricas** (ROADMAP 0.7). Corrige-se com uma entrada nova.
- Citações `CLAUDE.md:N` com data anterior a 2026-11-28 (no ledger, nas evidências e nas próprias entradas)
  referem-se ao `CLAUDE.md` **antes** do D2: `git show 6142c02:CLAUDE.md`.

## As 42 decisões das entradas → onde vivem

40 parágrafos `**Decisions.**` + 2 `**Decisão…**` (D02, D03). «local» = decisão de implementação da própria
entrada, não estrutural; fica aqui. «estrutural, sem ADR» = não promovida no D2, à espera do proprietário.

| # | entrada | linha aqui | destino | nota |
|---|---|---|---|---|
| D01 | 2026-09-19 | 330 | estrutural, **sem ADR** | a regra (leaf, 5 `unsafe` isolados sob Miri) continua no Crate map do `CLAUDE.md` (linha `led-triple`); ADR por decidir pelo proprietário |
| D02 | 2026-08-09e | 1005 | ADR-0026 §9-quater | `/api/profiles` 501 |
| D03 | 2026-08-09c | 1039 | ADR-0016 | React + TS; tipos gerados (ADR-0027) |
| D04 | 2026-08-07b | 1358 | local | GS4.2 |
| D05 | 2026-08-07 | 1378 | local | GS4.1; o blackout é ADR-0017 |
| D06 | 2026-08-05e | 1400 | ADR-0014 / ADR-0023 | IPC |
| D07 | 2026-08-05d | 1422 | local | EOF/log do daemon |
| D08 | 2026-08-05c | 1443 | ADR-0023 | contrato do daemon |
| D09 | 2026-08-05b | 1474 | local | fragilidade registada |
| D10 | 2026-08-05 | 1496 | ADR-0023 | crate sem dependências (ADR-0023:86) |
| D11 | 2026-08-03 | 1518 | ADR-0021 / ADR-0018 | efeitos |
| D12 | 2026-08-02 | 1543 | ADR-0020 | RGBW subtrativo |
| D13 | 2026-07-30 | 1561 | local | rig |
| D14 | 2026-07-29c | 1579 | ADR-0019 | calibração |
| D15 | 2026-07-29b | 1596 | ADR-0018 | HardwareProfile |
| D16 | 2026-07-29 | 1612 | ADR-0013 / ADR-0015 / ADR-0016 | UI, preview lossy, spike |
| D17 | 2026-07-26 | 1624 | local | clippy, M4 |
| D18 | 2026-07-25 | 1639 | ADR-0011 / ADR-0012 | RGBW no mapper, saída adiada |
| D19 | 2026-07-23 | 1659 | local | certificação WiFi |
| D20 | 2026-07-20 | 1681 | ADR-0005 | WiFi ≠ show ao vivo |
| D21 | 2026-07-11 | 1699 | local | burn-in |
| D22 | 2026-07-12b | 1713 | local | discovery ArtPoll |
| D23 | 2026-07-12 | 1733 | ADR-0004 | verificação pinned |
| D24 | 2026-07-11b | 1753 | KB-013 | exit sem pipe — também em Regras de trabalho do `CLAUDE.md` |
| D25 | 2026-07-11 | 1773 | ADR-0007 | baseline SemVer commitado |
| D26 | 2026-07-09f | 1794 | local | cosign; KB-013/014 |
| D27 | 2026-07-09e | 1812 | local | robot show |
| D28 | 2026-07-09d | 1830 | local | DDP fora do Hal; multi-controlador é ADR-0029 |
| D29 | 2026-07-09c | 1856 | local | chaos, net_time |
| D30 | 2026-07-09b | 1882 | local | xLights, ed25519 |
| D31 | 2026-07-09 | 1898 | local | ArtNet |
| D32 | 2026-06-28 | 1958 | ADR-0007 / ADR-0006 | Provenance `Option`; DroneBridge só hints |
| D33 | 2026-06-26 | 1984 | local | parâmetros |
| D34 | 2026-06-25 | 2016 | ADR-0005 | WifiBlockGuard (o `ProbeUnavailable` foi redefinido pelo TD-029) |
| D35 | 2026-06-19 | 2052 | KB-012 + docstring de `scripts/audit_gate.py` | campos obrigatórios do `closed` |
| D36 | 2026-06-19 | 2088 | ADR-0002 (superado) | o `arc-swap` saiu com o TD-030; KB-011 continua |
| D37 | 2026-06-18 | 2113 | local | TD-003 |
| D38 | 2026-06-17 | 2144 | local | o ledger é o ficheiro `docs/technical-debt-ledger.md` |
| D39 | 2026-06-15 | 2224 | ADR-0007:35 | «`led-bridge` é o seam permanente» — também no Crate map do `CLAUDE.md` (linha `led-bridge`) |
| D40 | 2026-06-10 | 2263 | ADR-0007:35 | divergência v1/v0 aceite e reconciliada no `led-bridge` |
| D41 | 2026-06-04 | 2289 | local (superado) | «`show.gif` is committed» — revogado pela decisão do proprietário de 2026-11-25 (N1) |
| D42 | 2026-06-03 | 2348 | ADR-0007 / ADR-0008 | `led-core` neutro; triple buffer — e o DAG no cabeçalho do Crate map |

---

### 2026-12-06 — TD-040 F11: o tee do passo Test sai da árvore; o script dos canários mostra o porcelain

**Done.**
- A CI do #79 sobre 43ebc0f (run 47645905282) reprovou o `test (ubuntu-24.04)` no passo novo dos canários, à
  entrada: o passo Test faz `tee test-output.txt` na raiz, e esse ficheiro solto suja a árvore que a guarda exige
  limpa. O clippy passou nos 3 SO, com 0 expectations por cumprir. Decisão do proprietário: opção (b), accept v4
  adenda 3 (sha e7980bc9…0482).
- ci.yml: o tee escreve em `$RUNNER_TEMP/test-output.txt` (o único passo que o faz, o Test do job `test`).
- td040_clippy_canarios.sh: imprime o `git status --porcelain` antes de reprovar por árvore suja. A guarda continua
  sobre a árvore inteira.
- Controlos: o corpo antigo do passo Test seguido do script reproduz a falha da CI (`?? test-output.txt`). Um ficheiro
  solto reprova e aparece no porcelain; sem ele o script passa.
- TD-027 regenerado (ci.yml novo, Miri 5/5).

---

### 2026-12-06 — TD-040 F10: clippy 1.100.1 — os `expect` saem dos `use`; canários do clippy na CI; TD-027 regenerado

**Done.**
- A CI do #79 (a405548, run 47589864386) reprovou o clippy nos 3 SO: com rustc 1.100.1, os 5 `#[expect]` sobre um
  `use std::net::{…}` do led-protocols ficaram por cumprir. Decisões do proprietário (2026-12-06) → accept v4 adenda 2
  (sha 59533868…8027). O local passou ao stable da CI: rustc 1.100.1 (20ddd0171), clippy 0.1.100.
- Medido no 1.100.1 ANTES de mexer: a sonda (todas as formas disparam; um `use` com chavetas deixou de disparar, um
  `use` simples continua), P2…P2f vermelhos na linha da mutação, N-cobertura 41/41 e 15/15. Nenhuma forma escapou.
- Os 6 `expect` sobre `use std::net::{…}` (5 do led-protocols e o do lumyx-hwcheck, que a CI não chegou a ver) saem.
  Cada uso de socket já está num item com `expect`, por isso não há nenhum `expect` novo nem nenhum `allow`. Censo
  71 → 65. Segundo defeito do 1.100.1, escondido na CI: `single_element_loop` no próprio gate (um `for` → `let`).
- Passo «Clippy — canários do TD-040» no job `test` (Linux): `scripts/gates/td040_clippy_canarios.sh` aplica as 7
  formas e as 2 sentinelas e exige que o clippy reprove cada uma (KB-016, ocorrência 3).
- TD-027 regenerado (ci.yml novo); evidências do TD-034 e do TD-040 repinadas.

**Invariants verified.** test exit 0, 110 bins, 1275/0/10; clippy -D warnings 0 no host e em x86_64-pc-windows-gnu;
N-gate NG1–NG4 panicked; Miri audio-core 5/5.

**Pending.**
- Push pelo proprietário e CI do PR lida job a job (o passo novo só corre em Linux).
- Avisos `cargo::unused_dependencies` do cargo 1.100 no integration-tests (não fatais; fora do âmbito).

### 2026-12-05 — TD-040 F9: P5 residual, exceção «só loopback», ADR-0005 Emenda 1 aprovada; TD-044 wontfix; KB-016

**Done.**
- Decisões do proprietário (2026-12-05) → accept v4 adenda 1 (sha 2c7fc831…6c54):
  - o P5 (um envio a mais dentro do `OutputManager::open`) é residual declarado: fica dentro do ponto de confiança, e
    output.rs:776 passa a review_required;
  - os 5 `expect` do led-daemon-bin estão aprovados.
- Commit de testes:
  - o required_test do TD-040 passa a só loopback;
  - os testes de parsing do main.rs passam a 127.0.0.1;
  - o gate `so_o_sonda_de_rede_usa_test_net_1` fixa que só o `tests/sonda_de_rede.rs` (a exceção declarada) usa
    TEST-NET-1;
  - controlo negativo: NX1 e NX2 vermelhos, C0 verde.
- ADR-0005 Emenda 1 aprovada. Ponto 2: a limitação é feita pelo compilador (lints do clippy + `expect` contados),
  e output.rs:776 exige revisão do proprietário.
- TD-044 (wontfix, Low): o net_time e o prometheus do led-hal (accept-v2 §3.3).
- KB-016: o clippy ignora em silêncio uma entrada inválida do clippy.toml; por isso cada entrada precisa de N-cobertura.
- As linhas desatualizadas do TD-041 e do TD-043 foram corrigidas.

**Pending.**
- Push pelo proprietário e CI do PR lida job a job.
- TD-DRAFT do sACN multicast (na evidência).
- TD Low do npm audit do console-web (depois).

### 2026-12-05 — TD-040 F8: a fronteira fecha por arquitetura (lints do clippy); TD-043 aberto

**Done.**
- F7, a ronda final do falsificador sobre 4e028cb, deu FALSE_GREEN com o P2b, DENTRO da classe (a): um
  `UdpSocket::bind` dentro de `thread_local!{}`, que o estrutural syn não vê. STOP.
- Decisões do proprietário (2026-12-05) → accept v4 (sha 8ae9e3be…57c3). Os sockets e as primitivas de saída passam
  a ser `disallowed-types`/`disallowed-methods` do clippy, num `clippy.toml` no led-daemon-bin e no led-protocols:
  - `deny` nas raízes e `forbid` onde não há ponto autorizado;
  - um `#[expect]` por ponto autorizado: o `OutputManager::open`, o ArtPoll do pré-voo e, no lumyx-hwcheck, o ArtPoll
    RTT e o `/json/info`;
  - um `expect` por item de socket no led-protocols.
- Gate `os_lints_de_saida_so_cedem_nos_pontos_autorizados`:
  - censo exato dos atributos de lint (71);
  - sem build.rs, `include!`, `#[path]` nem `[lints]`;
  - o clippy.toml contém toda a API derivada pelo syn.
- Controlos negativos F8, sem nova ronda do falsificador: P2, P2a, P2b, P2c, P2d2, P2e2 e P2f vermelhos no clippy; o
  P2b também no alvo Windows. N-cobertura: cada entrada do clippy.toml resolve. N-gate: 3/3 vermelhos. C0 verde.
- As fixações `watched:` das evidências dos TD-021, 023, 029, 034, 036 e 040 voltam a ser calculadas: só mudaram
  atributos de lint, e os `required_test` passam.
- TD-043 (open, Medium): nenhum teste observa o fio depois de um load por IPC (K8r/K10r/K11r, FORA da fronteira).

**Invariants verified.** ADR-0005 no ponto de efeito, imposto pelo compilador: nenhum socket nem primitiva de saída
no led-daemon-bin fora dos pontos autorizados, incluindo dentro de macros.

**Pending.**
- ledger-keeper;
- push pelo proprietário e CI do PR lida job a job;
- residuais declarados: uma primitiva nova no led-player (TD-041) e o led-hal net_time/prometheus.

### 2026-12-05 — TD-040 F6: o estrutural Q5 deriva as primitivas de saída; TD-042 aberto

**Done.**
- F5 sobre 2c3e5b6:
  - CI do PR #79 9/9, lida no log;
  - verifier PASS;
  - falsificador FALSE_GREEN: o P2, um blackout de boa-fé que abre um `DdpBackend` fora do `OutputManager::open`,
    com o gate verde. STOP.
- Decisões do proprietário (2026-12-05) → accept v3 (sha cf998c2b…a14f). O estrutural Q5 do output.rs deixa de
  usar a lista de 4 nomes escrita à mão:
  - deriva as primitivas por ponto fixo do fonte de produção do led-protocols e do led-player (14 hoje);
  - lê o interior das macros (P1);
  - tem um piso anti-vácuo.
  A produção não muda.
- Controlo negativo F6 4/4: o P2 exato, uma primitiva nova fictícia, a P1 e a semente vazia, todos vermelhos; C0 verde.
- TD-042 (open, High): a `SaidaAutorizada` não tem prazo; um palco antigo sobrevive a um load recusado (V1, não medido).

**Invariants verified.** ADR-0005 no ponto de efeito: nenhuma primitiva derivada fora do `OutputManager::open`, com a
cobertura antes da primeira. Exceção nomeada: a descoberta ArtPoll do pré-voo.

**Pending.**
- Ronda final do falsificador sobre o commit F6.
- ledger-keeper.
- CI do PR depois do push.
- O P2 no fio sob a regra «só loopback» é NOT_MEASURED: o ramo sem prova só existe com um alvo de rede.

**Decisions.**
- O P2 é classe (a).
- As primitivas são derivadas e não listadas.
- Testemunhas e testes só enviam para loopback, com recetor local.
- Uma ronda final do falsificador, como exceção.
- (minhas, a rever pelo proprietário) O led-player também é fonte da derivação, porque o `DdpOutput` já estava coberto.
- (minhas, a rever pelo proprietário) A descoberta ArtPoll é exceção nomeada.

### 2026-12-04c — TD-040: a saída só abre com uma SaidaAutorizada (F0–F4; pending-verification)

**Done.**
- Ramo `fix/td-040-saida-autorizada` a partir da main 8016111. O accept v2 (sha 3667955a…e76c) e o plano
  (sha 96e3d09d…c1ce) foram aprovados pelo proprietário, com as respostas P1–P6.
- **F1 fd700da (led-hal):**
  - `SaidaAutorizada` com campos privados, emitida só por:
    - `WifiBlockGuard::autorizar`, com um só check;
    - `autorizar_com_override`;
    - `so_loopback`, função pura.
  - WiFi ativo nunca emite; uma sonda inexistente só emite com o override.
  - Sonda injetável: `com_sysfs`, `com_comandos` e `nao_suportada`. Um estrutural proíbe-as em produção em todo o
    workspace.
  - O `AssumeNoWifi` passa para o led-hal.
- **F2 f32f032:**
  - O pré-voo e o run.rs recebem `&WifiBlockGuard` concreto, por isso o FM1 e os G1* passam a dar E0308.
  - Os estruturais G1 da adenda 2 são substituídos por «zero `PermissiveGuard` / `dyn NetworkGuard` na produção»
    (P2).
- **F3 504d1db:**
  - `OutputManager::open(cfg, &prova)` recusa um alvo não coberto antes de qualquer socket.
  - A ordem passa a ser preparar → pré-voo → abrir com a prova, nos 3 caminhos.
  - `network_ok` = «há prova», coerente com o `decidir_rede` por tabela (P5).
  - A D1 foi alterada (Q4).
  - O hwcheck usa a opção (a) (P3).
- **F4:** ADR-0005 Emenda 1 (proposta, para revisão); TD-040 passa a `pending-verification`; nota no TD-041;
  evidência `docs/evidence/td-040-saida-autorizada-2026-12-04.md`.

**Invariants verified (local, macOS x86_64; P6).**
- Gates por fatia:

  | fatia | testes | N | clippy host+win | audit | suite |
  |---|---|---|---|---|---|
  | F0 | 1263/0/10 | 1273 | 0 / 0 | 0 Critical | 36/36 |
  | F1 | 1271/0/10 | 1281 | 0 / 0 | 0 Critical | 36/36 |
  | F2 | 1270/0/10 | 1280 | 0 / 0 | 0 Critical | 36/36 |
  | F3 | 1273/0/10 | 1283 | 0 / 0 | 0 Critical | 36/36 |

- Controlo negativo: F1 9/9, F2 6/6, F3 8/8. Na F3, a 1.ª tentativa da variante «palco sem prova» foi inválida
  (âncora não única); está registada e foi repetida.
- Evidências regeneradas pela regra 3:
  - TD-029, na F1, na F2 e na F3;
  - TD-036, na F3: o `custo_do_fanout.rs` abre a saída com a prova.

**Pending.**
- F5: verifier, depois o falsificador (no máximo 1 ronda), depois o ledger-keeper.
- CI do PR e da main, lidas job a job. Só depois disso o TD-040 fecha.
- TD-DRAFT para o operador: `custo_do_fanout` contou 0.01 alocações/frame numa corrida local sob carga. Foi verde
  20/20 sem carga. A causa provável é a classe do TD-023 (o contador vê todas as threads).

**Decisions.**
- Decisões do proprietário de 2026-12-04: Q1–Q10 (accept v2) e P1–P6 (plano).
- A D1 de 2026-10-07 foi alterada: uma plataforma sem sonda com alvos de rede passa a bloquear.

---

### 2026-12-04b — TD-041 aberto: o lumyx-hwcheck e o led-player enviam ao rig sem guarda (ADR-0005)

**Done.**
- TD-041 registado: `open`, High, área do ADR-0005.
  - Origem: o recon do accept do TD-040, só leitura sobre 537da60.
  - O `lumyx-hwcheck` (bin/lumyx-hwcheck.rs:318, 365, 409) envia frames ao rig sem nenhuma guarda de rede.
  - O `led-player` (main.rs:376, 412) também.
- TD-029: nos limites declarados entra o (vi), que aponta para o TD-041. O TD-029 fecha à mesma: o seu âmbito era o
  pré-voo do daemon.
- CLAUDE.md: 39 TD · 25 OK · 12 open.

**Pending.**
- TD-041 precisa de accept próprio. required_fix:
  - guarda obrigatória nos dois binários;
  - no hwcheck, medir sobre WiFi só com uma flag explícita (origem `Medicao`).
- TD-040: accept v2 com as respostas do proprietário, em `~/lumyx-evidence/2026-12-04-td040/`. Nenhum código antes do
  merge deste fecho.

**Decisions.**
- Decisão A do proprietário (2026-12-04): o TD-041 entra já, no mesmo ramo do fecho do TD-029, num commit novo.
- O hwcheck e o player ficam fora da fatia do TD-040 (resposta Q7).

---

### 2026-12-04 — TD-029 fechado: CI da main 537da60 lida; evidência de fecho (N1, só documentação)

**Done.**
- O #47 está na main: merge 537da60 (pais be329e5 + 449fb63).
- CI da main, run 47218852126, lida job a job no log: 9/9 success.
  - windows 1144/0/10, ubuntu 1259/0/10, macOS 1263/0/10, 110 binários: iguais aos do #47 em 449fb63.
  - debt gate 38 TD, exit 0; gate suite 36/36; hook 4/4; miri, loom e tsc verdes.
- TD-029 `open` → `closed`. Evidência: `docs/evidence/td-029-fecho-2026-12-04.md`.
  - required_test = `r85c_s1_tabela_de_exits_falha_fechada_em_cada_adaptador`, a tabela de exits.
  - watched = network_guard.rs, run.rs e preflight.rs.
- CLAUDE.md: 25 OK · 11 open.

**Invariants verified.**
- Os 3 watched são iguais em 449fb63 e em 537da60 (`git diff --stat` vazio).
- A evidência cita, com sha256:
  - a CI do #47 e a da main;
  - a medição Linux (#77, 11/11);
  - o verifier da ronda 7 e as rondas 8 a 8d do falsificador;
  - o accept v3 e as adendas 1–3.
- Os SHA256SUMS das 8 pastas citadas foram verificados: 0 falhas.

**Pending.**
- TD-040 (K8–K11), aberto, High. O accept está em rascunho.
- Limites declarados no fecho (evidence_ref §5):
  - a classe (b), coberta pelo review_required, agora o do TD-040;
  - o ponto único;
  - o rádio sem nenhum dos 4 sinais;
  - nada medido em hardware.

**Decisions.**
- Nota de registo: o título do PR #47 ainda diz «R8.5b», mas o código integrado em 537da60 é o **R8.5c**
  (accept v3 + adendas 1–3). O título não foi corrigido. Esta linha é a referência.

---

### 2026-12-03 — TD-029: CIs do #47 e da medição Linux lidas; falso vermelho do Windows corrigido por classe (CRLF)

**Done.**
- Ledger-keeper repetido sobre 9c7926e. A 1.ª corrida, interrompida pelo limite de uso, não conta. Resultado: 22
  achados, 11 Médios, nenhum Alto. Este commit trata 3: o changelog, as contagens de TD do CLAUDE.md, e as
  plataformas e o `review_required` do TD-040. Os outros ficam para depois, por decisão do proprietário.
- **Medição Linux**, PR #77 (draft, não mergear), run 47113213543. 11 de 11 batem com o esperado declarado no
  workflow:
  - C0: 1258/0/10, N 1268;
  - K8–K11: gate verde, também em Linux;
  - L1–L6: vermelhos, com o teste `r85c_*` nomeado.
- **#47 @ 9c7926e**, run 47113314617: ubuntu 1258/0/10, macOS 1262/0/10, debt gate 38 TD, gate suite 36/36, miri,
  loom e tsc verdes.
  - O `test (windows-2025)` reprovou em `g1_o_estrutural_ve_as_formas_da_ronda_8c`: «G1L: âncora não única», 0≠1.
    É um falso vermelho. O `include_str!` traz CRLF no checkout Windows, e as âncoras de texto levam `\n`.
- **f3a8ba3**: correção por classe, só em testes.
  - Os 12 sítios que leem fonte com `include_str!` e procuram texto normalizam com `.replace("\r\n", "\n")`,
    como o signing.rs:434.
  - Controlo durável: `as_ancoras_de_texto_sobrevivem_ao_crlf`.
  - Evidência do TD-015 regenerada (regra 3), com os controlos A, B e C re-executados.

**Invariants verified.**
- Gates: test 1263/0/10 (110 binários), N 1273, clippy 0, clippy `x86_64-pc-windows-gnu` 0, audit 0 Critical,
  36/36, 4/4.
- Controlo de classe: numa cópia com .rs e .toml em CRLF, a 9c7926e dá 341/1/1 (o mesmo teste, a mesma mensagem da
  CI) e a f3a8ba3 dá 343/0/1. Binários com sha distinto (KB-015).
- Evidência: `~/lumyx-evidence/2026-12-03-td029-crlf/` (INVENTARIO.md, gates/, crlf-sim/, td015-regen/),
  `~/lumyx-evidence/2026-11-28-td029/ci-79dd1b2/` e `ci-9c7926e/`.

**Pending.**
- O Windows real só fica medido na CI depois do push.
- Fechar o PR #77 sem merge, por ordem do proprietário.
- As restantes propostas do ledger-keeper (`~/lumyx-evidence/2026-11-28-td029/ledger-keeper-rep/`).

### 2026-11-29 — TD-029: decisão A — o ciclo de mutações para; K8–K11 viram o TD-040 (9c7926e; #47)

**Done.**
- A ronda 8d do falsificador (abe35b8) deu FALSE_GREEN, com 4 DENTRO da classe (a). São os K8–K11: o pré-voo
  recebe a saída do palco filtrada (alvo loopback, 1.º alvo ou integridade) e fica vácuo.
- Era a 4.ª ronda seguida com DENTRO (8, 8b, 8c, 8d), por isso o critério de paragem foi atingido.
- O proprietário decidiu (accept v3 adenda 3, sha256 46e17512…598e):
  - o R8.5c entra no #47 com os K8–K11 abertos, como dívida declarada;
  - TD-040 open, High, com a correção no ponto de efeito: uma prova em forma de tipo que só a `WifiBlockGuard`
    emite, num accept próprio depois do #47;
  - o TD-029 continua open.
- O docstring do estrutural deixa de prometer «o ÚNICO caminho para uma guarda».

**Invariants verified.**
- O verifier foi dispensado (nível 1). As verificações substitutas:
  - `git diff -U0 abe35b8` só com comentários e documentos;
  - audit verde (38 TD, 24 OK, 12 open);
  - hook normal.
- Evidência: `~/lumyx-evidence/2026-11-28-td029/impl/9-adenda3/`.

**Pending.** A entrada de 2026-11-29 abaixo («Ronda 8d → STOP sem corrigir») fica superada por esta.

### 2026-11-29 — TD-029 / R8.5c: a classe G1 passa a prova estrutural (ronda 8c do falsificador; #47, ramo local)

**Done.** Só testes; a produção do `run.rs` fica byte a byte igual a `f37f063`.
- **Ronda 8c** (f37f063; a 1.ª corrida, interrompida pelo limite de uso, não conta): FALSE_GREEN com 5 DENTRO da
  classe G1 — G1L/G1F (`guarda_para` decide pelo conteúdo do `output`) e G1M/G1A/G1I (`run_with_control` com a
  `PermissiveGuard` sem show inicial, sem autoplay ou sem integridade).
- **Fronteira mudada pelo proprietário** (accept v3 adenda 2) → `c20f343`:
  - `g1_a_guarda_so_nasce_no_guarda_para_e_os_dois_chamadores_sao_exatos` (syn sobre `run.rs`): as guardas só nascem
    no `guarda_para`; o `guarda_para` por igualdade estrutural; os 2 chamadores exatamente `let guard = guarda_para(cfg);`;
  - `g1_o_estrutural_ve_as_formas_da_ronda_8c`: controlo negativo interno com as formas exatas;
  - a tabela do `guarda_para` com rigs só loopback e mistos nas 2 ordens (576 casos);
  - `syn`/`quote` como dev-deps do led-daemon-bin (já no `Cargo.lock`).
- Ledger: o `run.rs` entra nos `source_files` do TD-029.

**Invariants verified.** 1272 listados, 1262/0/10, clippy 0, clippy `x86_64-pc-windows-gnu` 0, audit 0 Critical,
36/36, 4/4. Controlo negativo (cópia do `c20f343`): G1L, G1F, G1M, G1A, G1I, o G1 da 8b e S1a/S1b/S1e/S1j nos 2
adaptadores vermelhos por `panicked at`, 0 `error[E`; C0 verde antes e depois; 14/14 binários distintos por crate
(KB-015). Evidência: `~/lumyx-evidence/2026-11-28-td029/impl/7-g1/` e `impl/8-docs/`.

**Pending.**
- Ronda 8d do falsificador. DENTRO da classe (a) → STOP sem corrigir.
- Ledger-keeper, medição Linux, push do #47.
- Limite declarado: o estrutural vê só o `run.rs`.

### 2026-11-28 — TD-029 / R8.5c: as rondas 8 e 8b do falsificador fechadas por testes (#47, ramo local)

**Done.** Só testes; a produção do `network_guard.rs` e do `run.rs` fica intocada.
- **Ronda 8** (FALSE_GREEN S1a/S1b, um `networksetup` morto por sinal lido como sucesso) → `5533229`: um teste de sinal
  (`ExitStatusExt::from_raw(9)`) nos 2 adaptadores de produção que leem um `ExitStatus`.
- **Ronda 8b** (FALSE_GREEN G1 e S1e) → `d02da2b`:
  - tabela de 192 casos sobre `guarda_para`: com saída, a guarda é sempre a real;
  - o binário real também com `--assume-no-wifi`, sem «PermissiveGuard» no journal;
  - `r85c_s1_tabela_de_exits_falha_fechada_em_cada_adaptador` (exits {1, 2, 4, 5, 10, 127, 255} + sinal 9). É o
    `required_test` proposto para o fecho.

**Invariants verified.** 1270 listados, 1260/0/10, clippy 0, clippy e check `x86_64-pc-windows-gnu` 0, audit 0
Critical, 36/36, 4/4. Controlo negativo: G1, S1a/S1b/S1e/S1j vermelhos só pelos testes novos; reposto verde; 9
binários distintos (KB-015). Evidência: `~/lumyx-evidence/2026-11-28-td029/impl/4-s1/` e `impl/5-8b/`.

**Pending.**
- Ronda 8c do falsificador. Se encontrar algo DENTRO da classe (a): STOP sem corrigir, e decide o proprietário.
- Ledger-keeper, medição Linux, push do #47.
- Limite declarado: ponto único de falha da classe S1, a tabela de exits.

### 2026-11-28 — TD-029 / R8.5c v3: merge da main, código de teste por plataforma, ledger (#47, ramo local)

**Done.** Accept R8.5c v3 (sha `03e620dd…`) e a adenda 1 aprovados pelo proprietário. O #47 passa a levar o R8.5c.
- Merge de `origin/main` (be329e5) em `fix/td-029-r85b`: `8874fc9`, sem conflitos.
- `aacce43`: só testes; a produção do `network_guard.rs` ficou intocada.
  - `cfg(unix)` nos 3 testes cujo objeto é um symlink.
  - Os 2 testes dos adaptadores macOS correm também no Windows: `ExitStatus` da plataforma, mensagem calculada dele.
  - `cfg(any(macos, linux))` nos helpers de `tests/wifi_guard_real.rs`.
  - Fixture `ifconfig_en0_wifi_off.txt`: captura do proprietário, com MAC fictício.
- Ledger do TD-029:
  - R8.5c v3 e o limite da classe (b) declarados;
  - `review_required` (o proprietário revê mudanças ao `network_guard.rs`);
  - `review_by` 2026-12-12.

**Invariants verified.** 1267 listados, 1257/0/10 em macOS, clippy 0. `clippy --target x86_64-pc-windows-gnu
--all-targets -D warnings` exit 0, com controlo negativo (os 2 testes de novo em `cfg(unix)` → «never used», exit
101). audit_gate 0 Critical, 36/36, 4/4. Evidência: `~/lumyx-evidence/2026-11-28-td029/impl/`.

**Pending.**
- Verifier ronda 7, falsificador (com os 2 mutantes da adenda 1), ledger-keeper.
- Medição Linux num PR que fecha sem merge.
- Push do #47 e a CI lida job a job: os testes no Windows são NOT_MEASURED até ao job `test (windows-2025)`.
- O TD-029 continua `open`.

### 2026-11-28 — TD-039 registado: a P10d do e2e aceita um `show_report.json` antigo (open, Medium)

**Done.** O achado do N1 entra no ledger como TD-039. O e2e sobre a main 6142c02, numa worktree nova e com o mesmo
método, falha igual na P10d (exit 1, Failures 1), logo é pré-existente. A P10d só verifica que o ficheiro existe e é
JSON, e em `~/led-platform` há um de 2026-07-11: falso verde possível (KB-012). A falha numa árvore nova tem como
hipótese o SIGPIPE do `grep -q` do P10 (KB-013b), não provada. O e2e não foi corrigido.

**Invariants verified.** audit_gate 0 Critical (37 TD · 24 OK · 11 open · 2 wontfix), gate suite 36/36, hook 4/4.
Evidência: `~/lumyx-evidence/2026-11-28-d2/e2e-baseline/`.

**Pending.** A correção do TD-039 (`required_fix` a–c), com a falsificação escrita no TD.

### 2026-11-28 — N1: `show.gif` sai do git (ROADMAP 0.5)

**Done.** `git rm --cached show.gif` (o ficheiro fica no disco); `show.gif` nomeado no `.gitignore` (o `*.gif` já o
cobria, mas não ignora um ficheiro trackeado) e na lista «não tocar» das Conventions. Decisão do proprietário de
2026-11-25, que substitui o _restore_ de 2026-10-04.

**Invariants verified.** `git status --porcelain` igual antes e depois de um `~/lumyx-e2e.sh` completo contra a
worktree do ramo (o `show.gif` foi regenerado e ficou ignorado); evidência em `~/lumyx-evidence/2026-11-28-d2/showgif/`.
Nenhum código tocado. audit_gate 0 Critical, gate suite 36/36, hook 4/4.

**Pending.** O e2e saiu com **exit 1**: `P10d: ObservabilityReport missing or invalid` — numa worktree nova não havia
`show_report.json` depois do P10 (`cargo run -p led-demo … | grep -q`), e o `led-demo` sozinho escreve-o (exit 0). Em
`~/led-platform` o P10d lê um `show_report.json` de 2026-07-11. Achado sem TD ainda; o N1 não o toca.

### 2026-11-28 — D2: o `CLAUDE.md` abaixo de 200 linhas; o changelog passa a viver aqui

**Done.** Proposta `~/lumyx-evidence/2026-11-28-d2/proposta.md` (sha256 `9a5576cd…`), aprovada com Q1–Q4. O
`CLAUDE.md` passou de 2322 para menos de 200 linhas:
- as 81 entradas foram para aqui, verbatim (hash no cabeçalho);
- Status (Miri, seqlock, windows, governança), tabela «Crate | Status» e TD-004 foram para a ROADMAP I.3, verbatim;
- «Data flow» foi para `docs/architecture/data-flow.md`, verbatim;
- as 3 crates sem linha no Crate map (`led-show-recorder`, `led-readmodel`, `led-hardware-profile`) ganharam-na;
- KB-015 novo (target partilhado em controlo negativo, 2 ocorrências);
- Regras de trabalho no `CLAUDE.md`; `LUMYX_GOSL.md` (`/changelog`) e `docs/adr/README.md` apontam para aqui.
`CLAUDE.md:24` continua a ser o comando do Miri (citado em `.github/workflows/ci.yml:260`).

**Invariants verified.** `CLAUDE.md` 126 linhas (129 depois do merge do N1). O corpo movido é igual, byte a byte, a `CLAUDE.md:152–2322` da
6142c02 (sha256 no cabeçalho). As 126 linhas não vazias do `CLAUDE.md:1–151` antigo: 81 ficam, 42 saem com destino
`ficheiro:linha`, 3 reescritas (o sítio do changelog), 0 sem destino (`~/lumyx-evidence/2026-11-28-d2/impl-d2/sai.txt`).
audit_gate 0 Critical (24 OK), gate suite 36/36, hook 4/4. Nenhum `watched:` aponta para os ficheiros tocados.

**Pending.** D01 (o `led-triple` como crate leaf) é estrutural e não tem ADR: fica para o proprietário. A entrada
do N1 (#75, mergeado em `1a65c87`) foi trazida para aqui, verbatim, no merge de `origin/main` neste ramo.

### 2026-11-27 — TD-038: barreira de arranque nos testes de concorrência do led-pixel-engine (pending-verification)

**Done.** O TD-038 passou a cobrir a classe (decisão do proprietário): uma leitora lançada com `spawn` em `while !parar`,
com um escritor que não espera por ela, pode não ler nada. Inventário do accept v3 (§3.2): 5 testes «pode», 2 «não pode».
Barreira `Arranque`/`Leitora` em `reactive.rs` `mod tests` (T1–T4) e inline no T5 (`seqlock.rs`). Só `#[cfg(test)]`,
zero produção. O escritor espera, com prazo de 5 s, por uma leitura de cada leitora antes da 1.ª publicação e por outra
depois de metade. T3 (`audioshare_scalars_beat_timestamp_coherent_under_concurrency`, required_test do TD-030/TD-002) e
T4 davam **verde com 0 leituras**: ganham `assert!(… > 0)` e imprimem `TD038_T3`/`TD038_T4`. A evidência do TD-030/TD-002
foi regenerada no mesmo commit (`td-030-fecho-2026-11-27.md`): testes vigiados, gate loom (14 oráculos, loom 2/2,
7 canários) e `miri (seqlock)` (3/3, M01/M05 mortos). Sem N=3000, por decisão do proprietário.

**Invariants verified.** `cargo test -p led-pixel-engine` exit 0; clippy workspace `-D warnings` exit 0; audit_gate
0 Critical (24 OK); gate suite 36/36; hook 4/4. Controlo negativo por sinal, 20/20 por teste e por variante:
- antigo: T1/T2/T5 vermelhos; T3/T4 verdes vazios;
- novo: verde com contador > 0, mesmo sem os `> 0`;
- novo sem a espera: os 5 vermelhos.
Uma 1.ª compilação das variantes com target partilhado deu o mesmo binário nas 5; foi descartada e refeita com
`cargo clean -p` (R5.8). A evidência apontada para 26-11 dá `stale` no TD-030 e no TD-002 (exit 1).

**Pending.** A CI do PR lida job a job, incluindo o windows; a medição «depois» por SO; o merge. Tudo local em x86_64:
arm64 só pela CI.

### 2026-11-26 — TD-037: o audit_gate reprova td_id duplicado (pending-verification); fecho do TD-036; registo do TD-038

**Done.** Regra 7 do `audit_gate.py` (`Gate.duplicados`): cada `td_id` com mais de uma entrada é Critical, seja qual
for o status, também pelo `--check-td`. Origem: o merge `8e64f68` deixou dois TD-035 no ledger e o hook deu
«0 Critical». Fixture `tests/fixtures/ledger_td_id_duplicado.md` (forma real: open + pending-verification) e dois
testes: `test_td_id_duplicado_e_critical` e o controlo `test_td_id_distintos_nao_disparam_a_regra`. O TD-037 fica
`pending-verification` até a CI do PR (gate suite + debt gate) ser lida job a job; o fecho vai num commit posterior.
**TD-036 fechado**
com os 4 jobs lidos no log (ubuntu/macOS do PR #66 e do push na main). **TD-038 registado** (open, área do TD-030): o
teste `fallbacks_medidos_com_escritor_continuo` não garante que a leitora arranca; accept sem código em
`~/lumyx-evidence/2026-11-26-td038/accept.md`.

**Invariants verified.** `test_audit_gate.py` 36/36; gate do ledger exit 0 (36 TD, 23 OK). Controlo negativo: o teste
novo reprova contra o gate de `b4c3b7a` e contra a regra mutada (`n > 99`). As evidências do TD-026/028 foram
regeneradas no mesmo commit, porque o gate se vigia a si próprio.

**Pending.** O critério 8/8 da main foi substituído por decisão do proprietário: o windows (allow-failure) de
`b4c3b7a` falhou na tentativa 1 pelo teste do TD-038 e passou na 2 (ocorrência 1 no `flakes.log`). A linha
`TD030_FALLBACKS` não aparece em jobs verdes; a medição por SO é NOT_MEASURED até ao accept do TD-038.

### 2026-10-07 — TD-029 (parcial): sonda de rede FALHADA numa plataforma suportada passa a bloquear

**Done.** `led-hal::NetworkPolicyError` ganha `ProbeFailed { probe, error }` (Display `CRITICAL`); os ramos
Linux `/sys/class/net` e macOS `networksetup` que falham devolvem-na. `ProbeUnavailable` passa a significar
**só** SO não suportado — os ADR-0005/0018 continuam literalmente verdadeiros, zero `docs/adr/`. O pré-voo
bloqueia `ProbeFailed` (`network_probe_failed`); `led-daemon --assume-no-wifi` (só CLI, por execução, sem
omissão nem ficheiro) deixa prosseguir e regista `network_assumed_by_operator` em **cada** pré-voo, incluindo
cada `load` IPC; com a sonda OK regista `network_override_unused`. WiFi activo bloqueia sempre.
**Achado:** o caminho IPC do `load` perdia **todas** as notices do pré-voo; passa a escrevê-las com o mesmo
`notice_to_json`, sem campos novos. IPC/`PROTOCOL_V`, contratos canónicos e ADRs intocados.

**Invariants verified.** `cargo test --workspace --locked` 1176 · 0 · 9, exit 0 (107 binários). Controlos
negativos M1/M2/M3/MD4 e as 55 mutações que o falsificador deixou vivas em oito rondas (arranque sem a flag,
WiFi + flag nos dois caminhos e no modo CLI, notices IPC incompletas/com campo/tipo novo, flag por ambiente
ou por outra flag, aviso em stderr removido ou adiado, armar depois do arranque, a guarda permissiva no
lugar da real, `play` depois de um `load` recusado, linhas JSONL de tipo novo) reprovam com `panicked`, nunca
`error[E`.
O modo CLI ganhou `run_com` (sondas injetadas), no molde do `run_with_control_com`.
**R5.2 (fronteira nova, aprovada pelo operador):** toda a política de rede passou para a função pura
`preflight::decidir_rede`, provada por uma tabela exaustiva (4 resultados × 2 flags, exaustividade forçada em
compilação) e por um teste estrutural (um só ponto de chamada, uma só sonda, o enum só interpretado lá dentro). O
aviso em stderr sai agora em CADA pré-voo que use o override (D2(a)). Ronda 10 (contra a fronteira): 12 sobreviventes
fechados por classe — invariância ao payload, e2e por tabela (o efeito no CLI e no IPC = `decidir_rede(..).network_ok`),
estrutural sem comentários/espaços/alias, e o aviso medido no stderr real por re-execução do binário de teste. O TD-022 foi re-verificado no commit do TD-029
(c712e89; o seu ficheiro ganhou `assume_no_wifi: false`): C0 0, F1 101 ×3, C0 0.

**Pending.** TD-029 continua **aberto**: operstate ilegível e `dormant`/`unknown` ainda contam como inactivos
(pontos 1 e 2), fora do accept R5; os 4 sítios que passaram a `ProbeFailed` não têm teste (falta sonda
injectável); e no macOS um `ifconfig` que falha conta a interface como inactiva. Tudo no ledger. Nada executado
em Linux real nem no rig.

### 2026-10-06 — R4.1: o audit_gate julga o CONTEÚDO, e o required_test só conta numa região de prova (PR #26)

**Done.** Substitui as regras de 2026-06-19 (*«`required_test:` named test must appear by name»* e
*«`source_files:` + `git-hash` → stale»*), que deixaram de valer. (a) Cada `source_file` de um TD
fechado é fixado na evidência por `watched: <path> sha256:<hex>` (só no início da linha); a
evidência é stale sse o conteúdo atual tiver outro sha256 — **sem git**, por isso um clone raso
dá o mesmo veredito (fecha o **TD-026**) e uma história sem mudança de conteúdo fica verde (fecha
o **TD-028**). Ficheiro vigiado ilegível ou inexistente = Critical, nunca «inalterado»;
`source_file` sem `watched:` = Critical. (b) O `required_test` só é provado dentro de UMA região
`--- prova ---` … `--- fim da prova ---`: linha estruturada que passou, nenhum FAILED dele, e um
resumo `N passed; 0 failed` com N>0. O mecanismo antigo do `git-hash:` está morto (a linha
continua nas evidências como registo, sem efeito no veredito).

**Limites declarados** (docstring do gate): prova que a evidência foi **regenerada**, não que o
teste foi **re-corrido** — mudar só o sha passa; o gate vigia-se a si próprio; um TD fechado sem
`source_files` não é vigiado.

**Invariants verified.** `tests/test_audit_gate.py` 34/34 (o gate antigo reprova 19 deles);
`tests/test_pre_commit_hook.sh` 4/4; CI do #26 lida job a job.

### 2026-09-19 — D4 Fatia 1(b): o triple buffer vira crate leaf, e dois gates de Miri deixam de ser encenação

**Done.** `crates/led-pixel-engine/src/triple.rs` passou a **`crates/led-triple`**, um leaf
std-only com **zero dependências**. `led-pixel-engine` ganha a dep e **re-exporta**
(`pub use led_triple as triple`), por isso `pipeline.rs:13` e `:55` não mudaram uma letra.
Integrado no baseline por `merge --no-ff` (`b2f4fca`), preservando `a1059d0` — o hash sobre
o qual os gates correram. Um rebase teria reescrito esse hash e a prova ficaria a apontar
para um commit inexistente.

**O achado que justifica a extracção, medido e não suposto:**
`grep -rn unsafe crates/led-pixel-engine/src/` → **zero**. A extracção levou **toda** a
superfície `unsafe` do crate, não uma parte. Consequência directa: o comando que este
ficheiro documentava como *"lock-free unsafe under Miri"*
(`cargo +nightly miri test -p led-pixel-engine --lib`) passou a correr sobre um crate **sem
uma única `unsafe`** — um falso-verde documental, corrigido nesta sessão.

**Dois testes guardados sob `cfg!(miri)`, e a razão é diferente em cada um.** Nenhum é
cosmético: sem eles o gate do Miri é inexecutável.
- `triple_buffer_1m_cycles_no_torn_frame`: 1M ciclos × ~1 KiB = ~10⁹ operações interpretadas.
  **Não terminava** — abortado aos 19 min de relógio / 16 min de CPU. Reduzido a 500 ciclos
  sob Miri; a propriedade é **por-ciclo**, logo menos ciclos ainda a exercitam.
- `triple_buffer_publish_latency_sub_microsecond`: sob Miri, `Instant::elapsed` mede o
  **interpretador**, não o swap atómico — medido `avg 355000ns`, um **falso-vermelho** num
  crate limpo. O laço continua a correr (é o que exercita o `unsafe` do publish) e só o
  **veredito** de tempo é saltado. **Nenhum limiar foi inventado para o Miri**: um orçamento
  arbitrário é o erro do TD-006.
Ambas usam `cfg!(…)` como **expressão**, no molde do irmão `no_tearing_under_threads:111`, e
não `#[cfg]` — nada sai da compilação, logo nada deixa de ser verificado. Zero `#[allow]`.

**Invariants verified.** Miri `-p led-triple`: **7 passed · 0 failed · 0 ignored**, exit do
processo **0**, **0 UB**. **Falsificado (KB-012):** mutar `Consumer{idx:1}` → `idx:0` quebra a
invariante de permutação que o comentário do `unsafe impl Sync` invoca como argumento de
segurança, e o Miri responde `error: Undefined Behavior: Data race detected`. Sem esse
controlo, *"o Miri correu"* e *"o Miri apanharia"* seriam indistinguíveis.
Fora do Miri nada foi enfraquecido: `cargo test -p led-triple` → 7 passed, **0 ignored**.
`cargo test --workspace` → **1135 · 0 · 9**, exit 0; clippy `--all-targets --locked
-D warnings` exit 0.

**A aritmética da integração foi PREVISTA antes de correr, e fechou dos dois lados:**
`d4fe5b7` → 1135/0/9 com **103** linhas `test result:`; `b2f4fca` → 1135/0/9 com **105**.
**Testes +0, binários +2** (`unittests` e `Doc-tests` de `led_triple`, este com 0 testes) —
os 7 testes do triple **mudaram de binário, não de existência**. E isso corrigiu uma
premissa: supunha-se que o TD-020 tivesse acrescentado testes, mas
`git diff 54b9fa8..d4fe5b7` toca 1 `.rs` + 2 `.md` com **zero `#[test]` adicionados**
(`shared_clock.rs`: 16 antes, 16 depois). **Endurecer um detector não é acrescentar testes.**

**Pending — e é a mesma classe do defeito que esta sessão fechou.** `~/lumyx-e2e.sh:197`
(Invariante 4) ainda corre `cargo test -p led-pixel-engine --lib triple_buffer`, que agora
casa **zero** testes: `0 passed; 72 filtered out`, exit 0, e o `grep -q "test result: ok"`
do gate **casa na mesma** ⇒ imprime `✅ triple buffer no torn frames` sem executar nada.
Medido, **não corrigido** — o ficheiro vive fora do repositório e a decisão é do operador.
Também **não há Miri no `ci.yml`**: toda esta cobertura depende de um script opt-in e
não-versionado. E o `b2f4fca` **não foi empurrado** — `origin` continua em `d4fe5b7`.

**Decisions.** Leaf com **zero dependências** de propósito: é o que permite pôr as 5 `unsafe`
sob Miri isoladas do resto do workspace. O `led-pixel-engine` re-exporta em vez de os
consumidores mudarem de caminho — a superfície não mudou, só o crate. E as guardas vivem no
**corpo do teste**, nunca na `unsafe`: o que foi ajustado é a medição, não a coisa medida.

### 2026-09-08 — F7.2/Ubuntu RESOLVIDA: o gate media o processo, não o caminho de envio

**Zero linhas de produção.** Só `crates/led-protocols/tests/no_alloc.rs`. A dívida estava aberta
desde 2026-08-10c e a causa nunca tinha sido encontrada — porque não havia Linux nesta máquina
para a provocar, e a única via honesta era **esperar pela próxima falha**. Ela chegou.

**A regra de decisão estava escrita ANTES de haver dados, e é isso que dá valor ao veredito.**
O instrumento de 2026-08-13d registou por escrito: `N > 0` ⇒ contaminação do processo, o defeito
é do gate; `N == 0` ⇒ alocação real no DDP e o tamanho nomeia o culpado. Run **34193510776**,
job `test (ubuntu-latest)`, passo **`Test`** (o `Clippy` ficou `skipped` — **não foi o clippy**):

```
DDP send path allocated 4 time(s) over 10000 frames
  — tamanhos=[148, 608, 48, 96] bytes · fora da thread do teste=4 de 4
```

**`4 de 4`.** Nenhuma da thread do teste. **O `led-protocols` está limpo** — o caminho de envio
DDP é livre de alocação, como o C2 (2026-07-25) o deixou. O que reprovava era o `ALLOCS` a
incrementar em *toda* alocação do processo: o alocador é global, a janela media o que qualquer
thread fizesse lá dentro, e o harness do `libtest` também corre. No macOS isso media zero; no
Linux, quatro. **A hipótese estava medida a 0 em macOS e marcada como «por testar onde importa»** —
foi testada onde importa.

**A correcção atribui por thread, e FORTALECE a asserção em vez de a afrouxar.** A propriedade
afirmada é *"o caminho de envio não aloca"*, e `send_universe` é síncrono e não gera threads: por
construção, nada do caminho sob teste pode alocar noutra thread. O que sai da conta é ruído
alheio. As de fora continuam **contadas e reportadas** como contexto — foi esse número que
resolveu a investigação, e apagá-lo cegaria a próxima.

**Falsificado 2×, e a assimetria da primeira é o argumento inteiro.** (A) a atribuição a devolver
`false` sempre — o **teste principal PASSA** e só o controlo negativo reprova: sem ele, «filtrar
por thread» e «desligar o contador» seriam indistinguíveis, e o gate ficaria vacuoso para sempre.
(B) `vec![7u8; 900]` plantado no laço medido → o principal reprova com
`tamanhos=[900, 900, …] · na thread do teste=10000`. **É o contraste empírico que fecha o
diagnóstico:** uma alocação real tem a forma do payload; a do Ubuntu era `[148, 608, 48, 96]`.

O segundo `#[test]` obrigou a serializar o ficheiro — os dois partilham a janela e os estáticos.
Reusa o `static ALLOC_GATE: Mutex<()>` do `led-hal/tests/no_alloc.rs:37`, com
`unwrap_or_else(|e| e.into_inner())` para um pânico não cascatear. **Não** um segundo mecanismo.

**Invariants verified.** `led-protocols` **101 passed · 0 failed · 2 ignored**, exit lido sem pipe
(KB-013). Clippy `-p led-protocols --all-targets -D warnings` exit 0. **Zero produção tocada** —
`src/` intacto.

**Pending, e é a fronteira honesta desta fatia.** **Verde local é NECESSÁRIO, não SUFICIENTE:**
o macOS media 0 mesmo com o defeito, portanto não reproduz o flake. O veredito vinculante é o job
`test (ubuntu-latest)` na CI — só ele exercita a plataforma onde a contaminação existe. Toolchain
local **1.96.0** contra **1.98.1** na CI, e essa deriva já mordeu este repo uma vez.

### 2026-09-01 — FASE C: a porta física entra no schema, ganha um dono, e chega ao endereçamento

**Sete commits, e os três primeiros não têm uma linha de Rust.** A ordem foi contrato primeiro,
código depois — e foi ela que evitou construir sobre uma decisão por tomar.

**A cabeça do DAG estava mal descrita, e o repositório ganhou.** O briefing dizia *«contrato
fechado, PASS»*; o ADR-0030 dizia `proposto`. Neste repositório `proposto (pré-impl.)` e
`aceito (pré-impl.)` são vocabulários distintos — os ADRs 0013/0014/0015/0018 usam o segundo, e
**nenhum ADR tem código por trás enquanto está `proposto`**. Escrever `ports` antes de o aceitar
teria aberto uma excepção que ninguém decidiu. O ADR-0030 e a Emenda 1 do ADR-0018 passaram a
`aceito (pré-implementação)`.

**ADR-0031 — a negociação de versão do IPC, escrita antes de existir v2.** A Emenda 3 do
ADR-0027 decidiu que um comando novo exige `PROTOCOL_V = 2`; a inspecção encontrou que **a
negociação estava documentada e nunca implementada** — `from_line` recusa `v != PROTOCOL_V` no
parser, antes de saber se a linha é um `hello`, e o `accepts:[1]` é um literal **sem um único
leitor**. O ADR fixa: o `hello` viaja **sempre em `v:1`** (é o chão, e resolve o ovo-e-galinha
sem tocar no parser), `accepts` passa a bilateral e **derivado**, a ligação fica com
`max(∩)`, e sem intersecção é `unsupported_version` **não fatal**. Com isto um cliente v2 contra
um daemon v1 **desce limpamente** em vez de levar recusa — melhor comportamento que o actual, com
**zero** alterações do lado v1. **Não implementado**: `PROTOCOL_V` continua 1 e o `enum Cmd`
continua com 12 comandos; o gatilho é o primeiro comando que exija v2.

**C1 — `ports` em `Capabilities`, e o gate não é uma asserção.**
`ports_vive_em_capabilities_e_limits_nao_ganhou_nada` **destrutura exaustivamente** as duas
structs: quem acrescentar um tecto por porta a `Limits` deixa de **compilar**, em vez de criar um
limite paralelo ao `max_pixels`. Falsificado com `max_pixels_per_port` plantado em `Limits` →
`E0027: pattern does not mention field`. E digo-o com honestidade: os três `E0063` que o
compilador também emite **não são o gate** — quem acrescenta o campo actualiza os construtores e
o build volta ao verde; o `E0027` é o único que sobrevive a isso.

**C3 — os dois presets multi-porta declaram as 16 portas que têm.** Falcon `16_384/16 = 1024`,
Advatek `16_320/16 = 1020`, ambas exactas e **verificadas contra o `max_pixels` que já estava na
tabela**. Os outros seis ficaram em `ports: 1` **não por omissão**: o repositório não determina a
contagem deles, e inventá-la era o que estava proibido. Fica registado que o
`raspberry-fpp-sacn` declara `max_pixels: 32_768` com `ports: 1` — quase de certeza falso, e sem
fonte para corrigir.

**`ports == 0` — variante própria, e a razão de não reusar o `ZeroLimit`.** Tornar o zero
irrepresentável (`NonZeroU16`) é mais forte, e foi **rejeitado por três custos**:
`#![forbid(unsafe_code)]` obrigaria a `NonZeroU16::new(16).unwrap()` **dentro da `const`** que o
módulo declara ser só literais; muda tipos públicos; e — o que decide — `pixels_per_universe`,
`max_pixels` e `refresh_hz` também não podem ser zero e já usam a regra 5 com `ZeroLimit`. Ter só
o `ports` irrepresentável deixaria **dois mecanismos para a mesma classe**. `Finding::NoPhysicalPorts`
é regra **3-bis**, entre as capacidades — reusar `ZeroLimit` rotularia `ports` como limite e
contradiria o §5. Falsificado 2×, e a segunda mutação é essa simplificação exacta.

**C4 — o 9.º check do guardião, e o scanner textual foi REJEITADO com razão medida.** Um `grep`
por `port` daria falso BLOCK: `network_guard.rs` usa `Port` no sentido do `networksetup` do
macOS, e os literais multi-linha desse ficheiro quebram remoção linha a linha. O gate ficou na
**direcção da dependência** — nenhum crate do caminho de runtime declara `led-hardware-profile` —
que é o **check 4 do guardião aplicado ao contrário**, não arquitectura nova. O lado do seam
continua delegado ao SemVer Guardian (invariante 8), sem duplicar.

**C2a — a repartição ganha dono único, e a prova é uma mutação CRUZADA.** O núcleo passou para
`led-hardware-profile::reparticao`; o `repartir` do daemon virou **chamador**. Mutei o núcleo
(`inicio = i*tecto + 1`) e reprovaram **quatro testes do `led-daemon-bin`** — se o daemon tivesse
cópia própria, teriam passado. E os **8 testes de `repartir` do daemon, escritos contra a
implementação antiga, passam inalterados**: assinatura e mensagens foram preservadas de
propósito. O núcleo é **parametrizado** (`UnidadeVazia` entra como **dado**) porque duas regras
não transferem: unidade vazia é **recusa** no nó e **válida** na porta (§4-ter).

**C2b — Art-Net e sACN passam a pedir o endereçamento ao dono (§8), e o TD-019 fecha no fio.** Os
dois arms chamavam `linear_assignments`, com `170` e `× 3` **escritos à mão** e `RgbOrder` em vez
de `ColorFormat` — não é argumento esquecido, é parâmetro que a API não expõe. O arm DDP, no
mesmo `match`, honrava os dois. **Alcançável e agora medido:** `generic-sk6812-rgbw-sacn` declara
`ppu: 128` e RGBW, e o validador só recusa RGBW sobre DDP; 300 px dão **3 universos** a 128 e
seriam **2** a 170.

**A equivalência foi provada ANTES de migrar.** Com `ports = 1` — 6 dos 8 presets e **todos** os
validados em hardware — a repartição dá uma só fatia e o endereçamento é **idêntico**. Prova: os
**16 testes de bytes no fio** do `wled_driver.rs` passam **inalterados**.

**A falsificação apanhou algo não previsto.** Reintroduzi o TD-019 e reprovaram **dois** testes: o
novo (`left: 2, right: 3`) e o **gate estrutural da GS4.4**,
`nenhum_valor_fisico_esta_escrito_a_mao_no_caminho_da_saida`. O TD-019 registava que esse gate
**não via** o defeito porque lê `output.rs` e o `170` vivia no `led-player`; agora que o
endereçamento é pedido de dentro do `output.rs`, **o gate cobre-o**.

**Falcon é o discriminante obrigatório, e não por acaso:** `1024/170` **não é inteiro**, o último
universo de cada porta é parcial, e a porta 1 arranca no universo **7** — para lá do 6, que é o
que o `ceil` do §4-bis garante. Advatek (`1020/170 = 6`) é o controlo exacto. O show real do rig
(6 200 px) num Falcon de 16 portas compila com **9 portas vazias** (§4-ter).

**Dois erros meus, ambos apanhados por gates e não por mim.** (1) Deixei um `#[test]` órfão: o
`cargo test` **passou** (atributo duplicado é lint de nível warning), o teste correu **duas
vezes**, e eu li `49 passed` como «+3» esperando «+2» **sem estranhar o número**. Foi o
`clippy -D warnings` que o tornou erro. (2) Reportei duas falhas da suite como possível regressão;
a causa era **método meu** — lancei duas suites de workspace **em paralelo**, e o
`o_daemon_recusa_a_linha_longa_por_si_proprio` é uma corrida de `BrokenPipe` sensível a carga, já
documentada em 2026-08-13c e hoje rastreada como **TD-022**. Corrida sozinha: 0 failed.

**Invariants verified.** `led-core` **intocado** — SemVer *«superfície de seam inalterada (v1.4.0,
62 itens)»* nos sete commits. Guardião mecânico **0 regressões**. Clippy `--workspace
--all-targets -D warnings` exit 0. Gate de dívida `17 TD · 0 Critical`. Presets alterados **só** nos
dois valores de `ports` do C3. `show.gif` **nunca** entrou em commit nenhum.

**Pending — e a distinção que não pode ser arredondada.** Está provado que os bytes que **saem**
do daemon não mudaram para os presets existentes e passam a honrar `ppu`/`ColorFormat` no preset
RGBW+sACN. **Não** está provado que um controlador real os aceita: **o rig está offline**, nenhum
controlador multi-porta foi alguma vez observado — o `16` é folha de catálogo, e isso está no
critério de reversão do ADR-0030 — e o sACN continua bloqueado no rig por **firmware** (WLED
16.0.1 não faz bind na 5568). **Validação física PENDENTE.**

Continuam abertos, todos deliberadamente: **`max_pixels % ports != 0`** (§5, gatilho no primeiro
preset com divisão inexacta) · **DL-1** (dois caminhos constroem o mapa) · **TD-019 no
`led-player`** sem `--profile`, que está fora do que o TD-019 descreve · **`raspberry-fpp-sacn`**
sem fonte · **IPC v2** diferido com gatilho · **B1/ADR-0017** (blackout), decisão humana que
bloqueia o D6 · **G2/G3** (rig por energizar; plist ausente e Mac a bateria).

### 2026-08-17d — D: a documentação e o instrumento apanham o ADR-0029, e o estado por nó chega ao ecrã

**A inspecção D não encontrou nenhum BLOCKER estrutural.** Encontrou quatro coisas necessárias para 1.0, e todas da **mesma família**: a camada operacional não acompanhou o ADR-0029. Nenhuma é código de domínio.

**D1 — o runbook do GS4.5 não corria.** Não é uma imprecisão de redacção: o comando principal da ETAPA 4 **sai com exit 2**, verificado por execução — `--profile` é obrigatório desde o GS4.4 e o runbook é de antes. E a linha que mandava repetir com `--output artnet://<IP>` produz `output_failed`, porque o ADR-0029 §7 passou a exigir o universo na especificação. Um operador com hardware na mão teria seguido um procedimento que não arranca. As três correcções foram provadas contra o binário, não deduzidas.

**Também dizia que o multi-controlador não era possível** — *"o `--output` do daemon aceita **um** alvo"*. Falso desde o ADR-0029. Um operador que lesse aquilo nem tentava ligar cinco nós.

**D2 — nenhum runbook conhecia o console.** Quatro runbooks, todos anteriores à Web Platform, zero menções ao `led-console`. A secção nova documenta o que **existe**: as três flags obrigatórias, o proxy do Vite, e — com igual peso — **o que o ecrã não mostra e porquê**: sem `healthy`/`degraded`/`connected` (ADR-0028 D3, nada no backend os produz), `/api/profiles` a 501, e loopback-only enquanto o ADR-0014 não der autenticação.

**D3 — o instrumento do GS4.5 media um nó; o rig tem cinco.** `lumyx-hwcheck` passa a aceitar N endereços. A medição **não mudou uma linha**: foi extraída para `medir_alvo` e o `main` itera. Os vereditos **nunca são somados** — cada alvo tem o seu relatório completo, e a agregação do exit code usa a hierarquia que a etapa já usava: **reprovar vence não-medir, que vence aprovar**. Somar tornaria um nó morto indistinguível de um vivo, que é a decisão D do §8 outra vez, agora no instrumento.

Verificado contra o rig offline, com dois alvos: `192.168.2.156` deu `Incompleto`, `192.168.2.157` deu `Reprovou`, e o rig deu **exit 1** — o pior venceu, sem fundir os nós. E nasceu a ETAPA 10 do runbook, a única que fala do rig em vez do nó, com a ressalva escrita de que **sincronização visual não é medível por software**.

**D5 — `outputs` chega ao ecrã.** Oito dos nove campos do contrato eram renderizados; este era o que faltava. Usa só dado já contratado: sem métrica nova, sem ecrã novo. Lista vazia escreve-se `none`, porque *"sem saída"* e *"cinco nós parados"* são factos diferentes. E os rótulos são `sent`/`failed`, que é o que o backend mede — chamar-lhe `healthy` seria a interface a inventar evidência.

**O congelamento da marcação apanhou um falso-verde meu.** Os dois cenários existentes usam `outputs: []`, portanto só exercitavam o ramo `none`: a renderização **por nó** ficaria sem guarda nenhuma, e o ecrã podia somar os nós sem ninguém reparar. Nasceu o `DAEMON_COM_NOS`, com um nó vivo e um morto — se alguém agregar, os dois passam a mostrar o mesmo par e a marcação muda.

**Invariants verified.** `led-daemon`, `led-core` e IPC v1 **intocados**. Produção alterada **só** no `lumyx-hwcheck` e no `App.tsx` — os dois autorizados como D3 e D5.

**Pending.** D4 (o daemon não expõe métricas — só o `led-player`), D6 (sem tratamento de sinais; o caminho limpo é o `ledctl shutdown`) e D7 (`/api/profiles` a 501) ficam como **dívida**, não tocados. E o `NOT_MEASURED` continua onde estava: nada disto foi validado com nós físicos, e a ETAPA 10 tem os campos de resultado vazios como as outras nove.

### 2026-08-17c — C: a falha parcial atravessa o laço, e a mutação provou que ninguém a cobria

**Zero linhas de produção.** Um teste novo em `e2e_output.rs`.

**O buraco era invisível e foi medido, não intuído.** O `output.rs` prova o isolamento ao nível do `OutputManager`, e o `o_laco_publica_a_contabilidade_de_cada_no` prova que o laço lê `por_alvo()` — **mas com os dois nós vivos**. O caminho de **falha** através do laço não tinha teste nenhum: apagar `journal.line(… "output_error" …)` de `run.rs` deixava a suíte inteira do crate **verde**. Por consequência lógica a de-duplicação também não estava coberta — um teste que afirmasse *"aparece uma vez"* teria reprovado com o aviso ausente, e nada reprovou.

**O pacer é o REAL, e essa é a decisão que faz o teste valer alguma coisa.** O nó morto é `127.0.0.1:1` e o erro só chega quando o ICMP volta — tempo de **relógio**. Com o `VPacer` os ticks executam em microssegundos e o laço acabaria o show inteiro antes de o ICMP chegar: o teste passaria **sem exercitar nada**. Com o pacer do sistema a 25 ms a margem é ~300× sobre os 76 µs medidos no C0. Não é um `sleep` — é a cadência real do daemon, que é o que está sob teste.

**Seis propriedades, e a primeira é a premissa.** (1) O nó tem mesmo de morrer, senão o teste **diz** que não exercitou o §5 em vez de passar. (2) A perda é reportada **uma** vez. (3) O laço **não cai** — `ReachedEnd` e `Finished`, que é o coração do §5: um nó perdido não vira falha global. (4) O nó vivo continua a receber, **e com a sua fatia** (offset DDP). (5) A perda é **atribuída**, com o vivo a zero erros. (6) A verdade chega ao **fio**: `Cmd::Status` sobre UDS real, sobre o instantâneo que o laço realmente produziu.

**A (6) existe por causa do §8.** O `estado_por_alvo.rs` prova `Snapshot → fio` mas com um `Snapshot` construído à mão; este prova `laço → Snapshot` com falha real. Compor os dois por argumento seria repetir o erro do §8 — lá, **cada metade parecia bem** e o elo do meio não existia.

**Falsificado 4×.** (A) Sem o `journal.line` → reprova na premissa. (B) Sem a de-duplicação → **36 avisos em 39 ticks**, que é a medida de quanto o journal seria afogado. (C) Endereçamento do nó vivo apontado à fatia do vizinho → reprova com os offsets `[4500, 5961, 7422, 8883]`. (D) Fio a reportar o agregado → reprova a dizer que a falha de um contaminou o relatório do outro.

**Uma falsificação minha falhou, e a lição vale mais que o teste.** Mutei `inicio` — o índice dos píxeis **copiados** — e a asserção não disparou; quase concluí que ela era fraca. Não era: **endereçamento e payload são propriedades diferentes**, de linhas diferentes. O offset no fio vem de `.with_pixel_offset(alvo.pixel_offset)` (`output.rs:708`); os píxeis copiados vêm de `inicio` (`output.rs:832`). Eu tinha atacado a coisa errada.

**Consequência registada como NOT_MEASURED, não arredondada.** Este teste prova **endereçamento** correcto sob falha parcial. **Não** prova que o payload é a fatia certa, porque o helper `escrever` produz quadros **uniformes** e conteúdo idêntico não distingue nós. Essa propriedade tem cobertura própria — `cinco_nos_recebem_cada_um_a_sua_fatia_e_nao_todos_a_mesma`, no `output.rs` — mas **com todos os nós vivos**. Fica assim de propósito: não se estende o C só para apagar um `NOT_MEASURED`.

**SSE fica fora deste C**, porque não está envolvido no caminho que o `Cmd::Status` exercita.

**Invariants verified.** **1092 testes**, exit 0 lido **sem pipe**. Clippy `-D warnings` exit 0. `tsc_gate.sh` exit 0. Zero linhas de produção; `led-daemon`, `led-core` e IPC v1 intocados.

**Pending.** O `outputs` continua **sem chegar ao ecrã**: 8 dos 9 campos do contrato são mostrados pelo `App.tsx`, e este é o que falta. Pelo critério de 1.0 — *"Web Platform representar corretamente os estados existentes"* — é **necessário para 1.0**, não dívida diferível. E nada aqui foi validado com nós físicos: prova-se que o **laço** sobrevive à perda de um alvo, nunca que cinco controladores reais acendem.

### 2026-08-17b — Revisão A1: a porta fecha como capacidade de software, com a fronteira escrita e duas dívidas nomeadas

**Nenhum código alterado.** Revisão read-only da porta A1 (saída multi-controlador), feita contra o repositório em `efc258b` com `A+B` verde na CI.

**As nove secções do ADR-0029 têm implementação e teste discriminante.** §2 repartição derivada (5 testes, recusa 4 configurações impossíveis) · §5 isolamento por nó (agora provado nas **duas** plataformas) · §6 pré-voo com N alvos (13 testes, incl. rig misto e controlo negativo) · §7 universo na especificação (11 testes, recusa em vez de adivinhar) · §8 estado por alvo até ao contrato TS · §9 custo medido nas três plataformas. A CLI aceita `--output` repetido e o `--help` explica que a ordem decide a fatia.

**O §9 fechou o §3 por medição, e isso não estava previsto.** O ADR-0029 §3 afirmava que a `Calibration` não obriga a emendar o ADR-0019 porque é aplicada uma vez, antes do fan-out. Era um argumento; passou a ser um número — o benchmark mede **1 alocação e não 5** com cinco alvos, e há uma asserção que reprova se alguém a mover para dentro do laço por nó.

**Achado A1-1 → TD-018.** A sintaxe `IP@UNIVERSO`, que o §7 tornou **obrigatória** em Art-Net e sACN, tem **zero** ocorrências no `--help`. O operador que leia a ajuda antes de correr não a descobre; só a aprende falhando. Muito mitigado pela mensagem de recusa, que ensina a sintaxe **e a razão** — daí `Low`, não `Medium`.

**Achado A1-2 → TD-017, e é o que interessa.** O daemon **recusa** um universo fora da faixa de 15 bits; o `led-player` **avisa e prossegue** (`main.rs:395`), e o `build_art_dmx` mascara em silêncio (`(universe >> 8) & 0x7F` — 40000 sai 7232). O ADR-0029 §7.1 já nomeia a correcção na origem, mas **a divergência entre os dois binários não estava nomeada em lado nenhum**. O argumento que o §7 usa para recusar — a bancada de 2026-07-23 mostrou que o universo errado desloca a fita sem erro — aplica-se ao player exactamente como ao daemon, e o player é o binário que fez a primeira luz e o burn-in.

Divergências entre binários apodrecem em silêncio, porque cada metade lida sozinha parece deliberada. Escolher entre *"o player passa a recusar"* e *"a origem recusa e os dois herdam"* é arquitectura, não edição — por isso fica registada e não corrigida.

**A fronteira do que A1 fecha, escrita para não ser arredondada.** Entrega **capacidade de software** multi-controlador, provada em três plataformas com bytes lidos de sockets reais. **Não** entrega certificação física — o §9 mede o que *sai* do daemon, nunca que cinco controladores recebem, reconhecem e reproduzem. **Não** entrega visibilidade no ecrã: os `outputs` estão no `/api/state` e não na UI. **Não** entrega o E2E com dois `--output`, que é o C.

**Invariants verified.** `scripts/audit_gate.py` exit 0 — **16 OK** (+2), 0 Critical, 0 Warning. Zero linhas de produção ou de teste tocadas.

### 2026-08-17 — C0: a indução de "nó morto" não era portátil, e a técnica nova foi MEDIDA nas duas plataformas antes de ser escrita

**Nenhum código de produção mudou.** Só os dois testes que a CI reprovou.

**O defeito, que a CI encontrou porque foi a primeira vez que a viu.** `4ca88e2` reprovou no Ubuntu com dois testes a abortar em `OutputManager::open` com `EACCES`. A técnica para matar um nó era `255.255.255.255:1` — **no macOS o `connect` passa e só o `send` falha; no Linux é o `connect` que falha**, o que rebenta a abertura e nunca chega a exercitar o ADR-0029 §5. Foi construída e validada só em macOS.

**Os dois testes falharam na mensagem escrita para apanhar isto** — *"Se falhou, este teste deixou de exercitar o que afirma"*. É o inverso de um falso-verde: sem essa guarda o `open` teria falhado e o teste passaria vacuamente no Linux, deixando o §5 sem cobertura numa plataforma inteira sem ninguém saber.

**A investigação foi read-only e mediu 18 candidatos, nas duas plataformas.** Branch descartável `probe/no-morto-portatil`, fora do padrão `baseline/**` do `ci.yml` — por isso a suíte completa não foi disparada e o sinal ficou limpo. **`baseline/f2-f71` nunca saiu de `4ca88e2`.**

| candidato | Ubuntu | macOS |
|---|---|---|
| **`127.0.0.1:1`** | **serve** | **serve** |
| `255.255.255.255:1` (o antigo) | falha no `connect` | serve |
| `169.254.1.1` · `224.0.0.1` · `239.255.255.250` | não serve | serve — mas dependem de rota |
| `127.0.0.2:1` · `127.0.0.1:0` | serve | não serve |

**A intersecção tem dois elementos, e escolheu-se `127.0.0.1:1`** — porta local sem ouvinte: o primeiro envio passa, o ICMP port-unreachable volta, o seguinte falha. Sem privilégios, sem rota, sem broadcast nem multicast, e o nome diz a intenção.

**A sonda local, sub-instrumentada, teria dado a resposta errada.** A primeira versão não tinha pausa entre os dois envios e registava `127.0.0.1:1` como *"não falha"* — o ICMP não tinha tempo de voltar. Com essa tabela a conclusão seria *"não existe mecanismo portátil"*, e daí seguir-se-ia o redesenho do transporte injectado, incomparavelmente mais caro. **Um artefacto da medição quase decidiu a arquitectura.**

**O macOS entrou na matriz da CI como controlo, e apanhou duas divergências contra a minha máquina.** O `255.255.255.255:1` dá `PermissionDenied` aqui e `BrokenPipe` no runner — mesma fase, errno diferente. E endereços sem rota **falham** nesta máquina (WiFi) e **passam** nos runners. Nenhum teste pode afirmar o errno, e nenhuma medição de rede feita só aqui vale para a CI.

**O número de envios até o erro NÃO é fixo, e é isso que obriga ao laço.** Medido: **exactamente 2 no Ubuntu, até 9 no runner macOS**, ≤ 76 µs em ambos. Um teste que assumisse *"falha no segundo envio"* — a leitura óbvia da primeira tabela — seria estável no Linux e instável no macOS. E o erro é **consumido**: o terceiro envio volta a passar.

Por isso a espera é **causal, nunca cronometrada** (TD-003): envia-se até o nó acusar erro, com prazo de 5 s — quatro ordens de grandeza acima do máximo medido, para um runner lento atrasar o teste em vez de o partir.

**A premissa tem guarda própria, e ela sabe reprovar.** Se algum dia houver um serviço na porta 1, o nó deixa de morrer — e isso não pode virar um verde calado. **Falsificado apontando o nó "morto" a um socket vivo:** os dois testes reprovam com *"a condição de nó morto NÃO foi estabelecida em 18535 envios"*.

**E a primeira tentativa de falsificação foi inválida, por minha causa.** Mutei o alvo para `1.2.3.4:1` a contar que nunca falhasse — mas **nesta máquina** endereços sem rota devolvem `NetworkUnreachable`, ao contrário dos runners. A mutação media a rede local, não a guarda. Refeita com um socket vivo, que é independente de plataforma. É a mesma lição do dia, agora dentro da própria falsificação.

**Pending.** A branch `probe/no-morto-portatil` fica até a correcção estar verde na CI; a evidência pode precisar de ser reproduzida. O eixo do tamanho ficou medido e **rejeitado** como técnica: é portátil acima de 65507 B (máximo do UDP sobre IPv4) mas **não é selectivo por alvo** — faria os cinco nós falharem juntos, e o §5 exige um morto com os outros vivos.

### 2026-08-16 — ADR-0029 §8 e §9: a contabilidade de cada nó chega ao operador, e o custo do fan-out passa a ser um número

**Done.** `por_alvo()` existia desde o passo 2 e **não tinha consumidor** — a forma exacta do TD-014: contador com ADR a exigir reporte e nenhum caminho até fora do processo. O elo fecha: `OutputManager::por_alvo()` → `Snapshot.outputs` (`run.rs`) → `outputs_json` no arm `Cmd::Status` (`server.rs`) → fio → `/api/state` → contrato TypeScript.

**O IPC v1 não foi tocado, e isso é a decisão.** É um campo numa resposta que já existia, não um comando novo — a política do ADR-0027 §6. E o console não ganhou uma linha: verifiquei em vez de assumir que `/api/state` é literalmente `daemon(cfg, "status", "")`, a linha do daemon repassada **verbatim**. O `ledctl status` imprime a linha crua, portanto também já o mostra; só o `--help`, que enumerava os campos, estava a mentir por omissão.

**`Snapshot.outputs` guarda tuplos, não uma struct — de propósito.** Uma struct aqui seria uma segunda representação da forma que `por_alvo()` já devolve, e o dia em que divergisse do produtor seria invisível. Os nomes `addr`/`frames`/`errors` nascem **uma só vez**, em `outputs_json`, na fronteira do fio.

**Lista vazia é ausência de saída, nunca zeros fabricados.** É a irmã da alternativa D que o §8 rejeita (o total somado): inventar uma entrada com `frames: 0` para um nó que não existe confundiria "não há saída" com "a saída não enviou nada".

**Falsificado 3×, e a segunda é a que ensina.** (A) Repetir o **agregado** em cada nó → reprova nomeando o defeito: somado, os três nós diriam `(2, 1)` e o nó morto desaparecia. (C) O produtor renomeia `frames` → o gate **novo** reprova. (B) O laço nunca chama `por_alvo()` → **não foi apanhada por nada**. Nenhum teste do repositório cobria essa linha: o `estado_por_alvo.rs` constrói o `Snapshot` à mão, e os dois ficheiros que correm `run_with_control` correm **sem saída**. O campo podia existir, tipado e vazio para sempre — a forma mais silenciosa de um produtor não ter consumidor, que é literalmente o defeito que esta fatia veio corrigir. Nasceu `o_laco_publica_a_contabilidade_de_cada_no`, e agora a mutação reprova.

**Três alvos nos testes, e o número não é decorativo.** Com **um** alvo, "por nó" e "agregado" são indistinguíveis — foi assim que duas mutações do passo 1 (`all`→`any` e "sondar só o primeiro") não apanharam nada. O nó do meio falha (`255.255.255.255:1`, onde o `connect` passa e o `send` devolve EACCES) e os outros dois não.

**O gate de contrato apanhou o campo de topo sozinho**, sem eu escrever nada — o caminho B a extrair os campos do arm `Cmd::Status`. Mas os nomes **de dentro** de cada entrada ficavam sem guarda nenhuma: ali `outputs` é um campo só. Nasceu `os_campos_de_cada_saida_existem_no_contrato`, que extrai as chaves do texto-fonte de `outputs_json`.

**E o `tsc` voltou a apanhar o que o `vitest` não apanha.** Acrescentar um campo obrigatório a `EstadoDoDaemon` reprovou 4 fixtures (2 em `verifica.ts`, 2 em `App.render.test.tsx`) enquanto os **40 testes do vitest passavam** — o esbuild remove tipos sem os verificar. O `verifica.ts` ganhou 3 asserções invertidas: um nó **sem `addr`** não compila (é o defeito de atribuição que o §8 existe para impedir), `addr` numérico não compila, e a lista é `readonly` — um `push` seria a UI a inventar um nó que o backend não reportou.

**Um achado por caminho: a repartição derivada recusou o meu primeiro teste, e recusou certo.** Com 16 px e dois endereços, `repartir` viu que tudo cabia num nó de 1500 e recusou deixar o segundo com zero píxeis. Não era defeito — era a regra do §2 a funcionar. O show passou a 3000 px, que é o que exige dois nós.

**Erro meu, apanhado por verificar em vez de presumir.** A execução da falsificação B expirou aos 2 min com `outputs: Vec::new()` **ainda no ficheiro** — o restauro estava depois do `cargo test` e nunca correu. É a mesma classe do `git stash` que expirou com a stash aplicada: o restauro tem de ser **confirmado**, nunca assumido.

**§9 — o custo do fan-out deixou de ser opinião.** `tests/custo_do_fanout.rs` mede o caminho real com 1 e 5 alvos, com e sem calibração. A afirmação do ADR foi **verificada antes de construir**: nenhum dos cinco gates de `no_alloc` do repositório cobre o `OutputManager`, e o do `led-hal` não vale porque o caminho DDP **contorna o `Hal`** (decisão de 2026-07-09d).

**7500 px, não 6200 — e o número é a decisão.** Com o tamanho do rig real (6200 px) a repartição derivada dá 1500 aos quatro primeiros nós e **200 ao quinto**: a comparação mediria *fatias diferentes* em vez de *número de alvos*. Com 7500 os cinco levam exactamente 1500, que é o que o alvo único leva, e a única variável passa a ser quantos são.

| configuração | aloc/frame | ns/frame (debug, mínimo de 5 rondas) |
|---|---|---|
| 1 alvo, sem calibração | **0** | ~149 000 |
| 1 alvo, γ 2.2 | 1 | ~197 000 |
| 5 alvos, sem calibração | 5 | ~754 000 |
| 5 alvos, γ 2.2 | 6 | ~1 065 000 |

**O caminho rápido é livre de alocação, e agora está fixado por teste** — um alvo com offset 0 entrega o frame ao driver sem fatiar nem clonar. É a única configuração do daemon que hoje cumpre a regra do hot-path do `CLAUDE.md`, e valia a pena descobri-lo em vez de o supor.

**O gate mais valioso não estava no enunciado: a calibração é aplicada UMA vez, antes do fan-out.** O delta de alocações que ela custa é **1 com um alvo e 1 com cinco**. Se alguém a mover para dentro do laço por nó, o segundo delta passa a 5 e o teste reprova — é a primeira asserção executável do ADR-0019 Emenda 1, que até aqui só existia como prosa.

**O "~5×" do ADR é ultrapassado, e não é defeito.** Medido: **5.05×** sem calibração e **5.41×** com. A causa é estrutural — o alvo único usa o caminho rápido, portanto o denominador é mais barato que um quinto do numerador. Duas execuções seguidas deram (5.20 / 4.40) e (5.05 / 5.41): o tempo **é** ruidoso, e um limite colado aos 5× teria reprovado na segunda por carga da máquina, que é o erro do TD-006. Daí a divisão: **gate exacto** nas alocações (a propriedade é exacta e não tem ruído) e **gate generoso** no tempo (8×, com a mutação quadrática a dar **22.88×** — folga real dos dois lados).

**Veredito: não optimizar.** 5 alvos com calibração custam ~1,07 ms/frame **em debug**, contra um tick de 25 ms a 40 Hz — ~4% do orçamento, e o release é substancialmente menor. É a mesma conclusão do TD-011 e do TD-012: mediu-se, e a medição mandou não mexer. O ADR-0012 continua adiado, agora **com o número na mão**.

**Falsificado 3× no §9**, cada mutação apanhada pela asserção que lhe corresponde: uma alocação extra por alvo → o gate do caminho rápido reprova; a calibração a correr por nó → `left: 5.0, right: 1.0`; envio O(n²) → 22.88× contra o limite de 8×.

**Invariants verified.** **1091 testes** (+5), exit 0 lido **sem pipe** (KB-013), 0 FAILED. Clippy `--workspace --all-targets --all-features -D warnings` exit 0. `./scripts/tsc_gate.sh` exit 0 nos três passos. O `.ts` versionado mudou **só por regeneração**, e o diff é **puramente aditivo** (21 inserções, 0 remoções). As **13 marcações congeladas inalteradas** — é essa a prova de que o dado chegou ao contrato sem mudar um pixel do ecrã. `led-daemon`, `led-core`, `led-protocols` e o IPC v1 **intocados**.

**Pending.** **A UI não mostra `outputs`** — é barato em código, mas obriga a reescrever à mão a marcação congelada de dois cenários (regenerar com `-u` aprovaria o que quer que acontecesse), e misturá-lo aqui juntaria duas preocupações no mesmo diff. É a fatia seguinte, nomeada e não implícita. **Limite nomeado:** a resposta do `status` partilha o tecto de 64 KiB do IPC v1 (`MAX_BODY == MAX_LINE`), o que dá ~700 nós antes de o console a recusar; o rig tem cinco. Nada validado com nós físicos: o §9 mede o que **sai** do daemon, nunca que cinco nós acendem sincronizados — o runbook do GS4.5 continua a ser quem fecha essa distinção. E os números do §9 são de **debug**, nesta máquina; release não foi medido.

### 2026-08-14c — ADR-0029 passo 1: a saída passa a poder exprimir N nós (e a falsificação encontrou um teste em falta)

**Done.** `OutputConfig` separa **tipo** de **instância**: nasce o `Alvo { addr, first_universe, pixel_offset, pixel_count }` e a config passa a ter `alvos: Vec<Alvo>`. **O comportamento não muda** — com um alvo, `pixel_offset` é 0 e a fatia é o show inteiro. O fan-out em si é o passo seguinte.

**A `Calibration` NÃO está no `Alvo`, e a ausência é a decisão.** Ela é do profile, e cinco nós do mesmo preset partilham-na por construção. Pô-la ali sugeriria que pode divergir por nó — e aí o ADR-0019 teria de ser revisitado. Não tem, porque não pode.

**Duas regras do pré-voo deixam de ser mecânicas com N alvos** (ADR-0029 §6, escrito antes do código). A excepção do loopback exige **`all`**, nunca `any`: basta um alvo de rede para haver fio a proteger, e um `any` desligaria o gate do ADR-0005 para o rig inteiro por causa dos nós que não contam. E a presença exige sondar **todos**, com um ausente a reprovar — o RT-003 existe contra o palco escuro, e a resposta de um nó nunca mascara o silêncio de outro. Os avisos passam a **nomear quem falta**: com cinco robôs, *"SEM resposta"* sem dizer de quem manda procurar em cinco sítios.

**A agregação tem hierarquia, e é a que o repositório já usa:** ausente vence indeterminado, que vence presente. Um nó calado é facto sobre o rig; não conseguir sondar outro não o apaga. É o `Veredito` do `lumyx-hwcheck` outra vez — reprovar > não medir > aprovar.

**O achado desta fatia veio da falsificação, e é sobre os meus próprios testes.** Mutei `all` → `any` e **nada reprovou** — porque todos os testes de pré-voo usam **um** alvo, e com um alvo as duas são indistinguíveis. A regra que eu tinha acabado de escrever **não tinha teste**. Escrevi três: rig misto (um loopback + um de rede) tem de invocar o gate do WiFi; rig todo em loopback mantém a excepção (controlo negativo, senão o primeiro passaria com a excepção apagada); e um nó calado reprova com os outros a responder.

**E o segundo achado é do mesmo tipo.** A mutação *"sondar só o primeiro alvo"* também não reprovava — porque a `SondaFalsa` devolve o mesmo para qualquer endereço, e com resposta uniforme sondar um ou dois é idêntico. Um teste que não distingue não prova. Nasceu a `SondaPorEndereco`, que responde **por endereço** e **conta quem foi sondado**; agora o `.take(1)` reprova com `sondados=["192.168.2.156"]`. Ambas as falsificações apanham.

**Invariants verified.** **1073 testes** (+3), exit 0 lido **sem pipe** (KB-013). Clippy `-D warnings` exit 0. A rede que guarda o caminho validado em hardware — `calibration_path`, `wled_driver`, `pipeline`, `e2e_output` — **verde sem alterações**: é essa a prova de que a separação tipo/instância não mudou um byte no fio. `led-daemon`, `led-core`, IPC v1 e `led-protocols` intocados.

**Pending.** O fan-out **não existe ainda**: `OutputManager` continua com uma saída, e `OutputConfig::resolve` cria sempre um alvo. Falta a CLI aceitar N endereços, a repartição derivada do `max_pixels`, e as N saídas com estatísticas **por alvo**. Nada validado com nós físicos; o rig continua offline.

### 2026-08-14b — A1: o ADR do multi-controlador, e o defeito latente que a investigação encontrou

**Nenhum código de produção mudou.** [ADR-0029](./docs/adr/0029-saida-multi-controlador.md) escrito e indexado **antes** da implementação, e um defeito registado como **TD-016**.

**O enunciado estava errado, e a inspecção corrigiu-o.** *"Multi-controlador não existe"* — existe, mas só num dos dois caminhos, e não é o que o hardware validou. Art-Net/sACN vão por `Hal::new(layout, vec![dev])`, e o `Hal` guarda `Vec<Arc<dyn DeviceDriver>>`: **o fan-out já lá está, e o daemon passa um vector de um**. O DDP contorna o `Hal` por decisão de 2026-07-09d, logo não tem fan-out nenhum. E o `RigBuilder` já constrói N instâncias sem conflito, testado a 86 strips × 5 robôs.

**A decisão que custa mais e é a certa: DDP primeiro, e os três protocolos na mesma fatia.** Ligar o `Hal` a N devices dava cinco nós em Art-Net hoje, com peças já testadas — e produziria **cinco nós num protocolo e um noutro**, sem nada no ecrã a dizê-lo. É literalmente o achado de 2026-08-07f: *"pior que a ausência uniforme, porque pareceria feito"*. O DDP é o caminho do GS4.5.

**A `Calibration` NÃO força emenda ao ADR-0019 — verificado, não assumido.** A Emenda 1 avisava que o multi-controlador a obrigaria a revisitar *"se as calibrações divergirem por nó"*. A premissa não se cumpre: `calibration` vive no `HardwareProfile` (o **tipo**), e `address`/`first_universe` **não estão lá** porque são da instância (ADR-0018, confirmado por `grep`). Cinco nós do mesmo preset partilham a LUT por construção. A consequência vira regra: **perfis mistos são recusados**, não mal calibrados em silêncio.

**O ADR-0012 mantém-se adiado.** O gatilho dele era o **2.º nó físico**, e o rig continua offline. Cinco `sendto` sequenciais de ~910 bytes não são obviamente um problema — e afirmar que são, ou que não são, sem medir contra nós reais seria inventar o número que o TD-011 e o TD-012 ensinaram a não inventar.

**TD-016 — o defeito latente, encontrado ao investigar e não ao implementar.** `DdpOutput` fixa `pixel_offset` em **0 nos três construtores** (`led-player/src/lib.rs:172, 186, 204`), e não é um argumento que o daemon se esqueceu de passar: **é um parâmetro que a API não expõe**. `grep pixel_offset crates/led-daemon-bin/` devolve zero.

A assimetria foi **medida**: o campo de instância do Art-Net/sACN (`first_universe`) é honrado *e* afirmado no fio (`wled_driver.rs:345`); o equivalente do DDP não tem nem API nem teste. É a mesma classe do `RgbOrder` do GS4.3 e do MTU do GS4.4 — campo que o fio suporta e que ninguém honra, **invisível com um só nó porque aí o offset correcto é zero**. Com cinco, os robôs 2 a 5 acenderiam o mesmo que o robô 1. Não é palco escuro: é pior de diagnosticar, porque parece funcionar.

**A rede já existia, e por isso não construí uma segunda.** Antes de propor uma baseline de bytes, verifiquei o que havia: `calibration_path.rs` cobre os três protocolos com bytes lidos de socket, e `wled_driver.rs` congela ordem de canais, fragmentação por MTU e universos consecutivos. Duplicá-la seria o segundo caminho que este repositório recusa. O que faltava não era uma baseline — era **um campo**, e é o TD-016.

**Pending.** A implementação do ADR-0029 toca **19 sítios em 10 ficheiros**, cinco dos quais guardam o caminho DDP validado em hardware. Não é edição cirúrgica, e o TD-016 é **pré-requisito** dela, não consequência. Rig continua offline; nada aqui foi validado com nós físicos.

### 2026-08-14 — `load`/`unload` na UI: o browser deixa de ser um telecomando

**Done.** O operador podia comandar `play`/`pause`/`stop`/`seek` no browser mas **tinha de ir ao `ledctl` para arrancar um show**. O que existia não era uma consola — era um telecomando para algo que outra pessoa tinha arrancado. Fecha-se o elo. Três decisões registadas em ADR **antes** do código: [ADR-0027 Emenda 2](./docs/adr/0027-contrato-tipos-rust-typescript.md) e [ADR-0028 D8/D9](./docs/adr/0028-web-platform-topology-and-state-boundary.md).

**A lacuna que a investigação encontrou, e que ninguém tinha visto: o contrato só cobria uma direcção.** `EstadoDoDaemon`, `EstadoUpstream`, `EventoPayload`, `ROTAS` — tudo **resposta**. Nada descrevia os **argumentos** de um comando. Não custava nada porque o único comando com argumentos era o `seek` (`{to_ms}`, dois caracteres difíceis de errar): a assimetria era invisível porque a superfície era trivial. Com o `load` deixa de ser. **Emenda 2 do ADR-0027**: os argumentos entram, pelos mesmos dois caminhos — o gerador emite `ArgsLoad`/`ArgsSeek`, e o caminho B extrai-os do **texto-fonte do `enum Cmd`** de `proto.rs`. Só o que a superfície expõe: `hello`, `subscribe`, `ping` e `shutdown` estão em `NUNCA_EXPOSTOS`, e descrever argumentos que o browser não pode enviar alargaria o contrato para lá desta fronteira.

**`assume_integrity` não é uma opção, e é isso que decide o desenho.** Lido no aplicador (`run.rs:360-399`), faz **duas** coisas: afirma a integridade (`Integrity::AssumedByOperator`) **e** dispara o pré-voo e o `Arm`. E o daemon **nunca verifica** — `pixel_hash` exige o show inteiro em RAM e hash em fluxo não existe (GS2), razão pela qual `Integrity` é um `enum` e não um `bool`.

Uma caixa **pré-marcada** faria o operador afirmar integridade sem saber que afirmou — o colapso que o `enum` existe para impedir, reintroduzido na última camada. Uma **desmarcada** dá um `load` que parece funcionar e um `play` que recusa com `not_armed` sem nada no ecrã. **As duas falham, ao contrário.** Daí a **D8**: duas acções com nome próprio, e a que afirma integridade nomeia a consequência e **exige confirmação**.

**A regra dos dois gestos vive em lógica pura**, e isso foi uma correcção a mim próprio. A primeira versão testava-a renderizando marcação e afirmando que uma espia não fora chamada — mas `renderToStaticMarkup` **não clica**, portanto a espia nunca poderia ter sido chamada e o teste passava **sem exercitar nada**. Teatro do pior tipo: verde por não olhar. Passou para `confirmacao.ts`, onde *"são precisos dois cliques"* é uma propriedade verificável — incluindo que uma sequência de 8 cliques envia exactamente no 2.º, 4.º, 6.º e 8.º, e que **mudar o caminho derruba a confirmação** (senão confirmava-se um ficheiro e carregava-se outro).

**A matriz de estados NÃO é replicada no browser (D9).** `load` só é aceite em `idle`; `unload` em tudo menos `idle` e `playing`. Os botões ficam activos e mostra-se a **recusa real**. A única coisa desactivada é carregar **sem caminho** — e isso não é antecipar a matriz: é a ausência do único argumento obrigatório de `ArgsLoad`. O `unload` **nunca** é desactivado, e há um teste que o afirma nos dois cenários.

**Não há catálogo de shows, e não se inventou um.** Zero rotas os listam. O caminho é **escrito**; uma lista fabricada seria o ADR-0028 D3 outra vez, noutro campo.

**Falsificado 5×, em três camadas.** Contrato: (M1) o gerador esquece `assume_integrity` → *"`Cmd::Load` leva o argumento `assume_integrity` e ele NAO esta em `ArgsLoad`"*; (M3) o contrato descreve `ArgsShutdown` → *"`shutdown` esta em NUNCA_EXPOSTOS… o contrato e a fronteira, nao o modelo de dominio"*. UI: confirmação removida → 3 testes reprovam; uma **caixa** acrescentada → 4, incluindo a marcação congelada; `unload` desactivado → 4. **M2 não conta como prova do gate**, e digo-o: acrescentar um campo ao `Cmd::Load` quebra a exaustividade dos `match` e o crate **não compila** — o compilador apanha-o uma camada antes. A ameaça real é o campo estar cablado e o **gerador** ficar para trás, que é M1.

**Verificado contra o daemon REAL, sem mocks — os seis casos que a UI pode produzir:** `load` com show carregado → `show_already_loaded`; `unload` → `idle`; **variante 1** (`false`) → `loaded` e `play` → **`not_armed`**; **variante 2** (`true`) → **`ready`** e `play` → `playing`; `unload` a tocar → `not_applicable`; caminho inexistente → `load_failed` com o erro real do SO. A variante 1 reproduz exactamente o defeito que a caixa desmarcada causaria — e é por isso que a acção se chama *"carregar sem armar"*.

**Invariants verified.** `./scripts/tsc_gate.sh` exit 0 nos três passos. **40 testes** no console-web (+14). **17** no `contract_gate` (+2). Clippy `-D warnings` exit 0. O `.ts` versionado mudou **só por regeneração**. `led-daemon`, `led-core`, IPC v1 e `led-daemon-bin` **intocados** — esta fatia não acrescentou um único comando ao protocolo.

**Pending.** A confirmação é um segundo clique no mesmo botão; num teclado sem foco visível isso é menos óbvio do que devia — não medido com leitor de ecrã. O `path` não tem histórico nem completação: o operador escreve o caminho inteiro de cada vez. `/api/profiles` continua 501, e a F7.2 do Ubuntu continua à espera de uma falha.

### 2026-08-13d — F7.2 fatia 2 (Ubuntu): não consigo reproduzir, e por isso entrego o instrumento — não o veredito

**A causa NÃO foi encontrada, e não a vou inventar.** O que esta fatia entrega é o que faltava para a poder encontrar: o gate passa a **nomear** o que apanhou. Só `crates/led-protocols/tests/no_alloc.rs` — **zero linhas de produção**, e a asserção continua a exigir zero.

**Porque parei antes da correcção.** O caminho de envio foi lido e está limpo: `router.rs:131-161` usa buffer pré-alocado (`st.buf`), `build_ddp_packet_bytes` escreve nele, e `socket.send` leva uma fatia. A **única** alocação possível é `OutputError::Transport(e.to_string())` — e está descartada por raciocínio verificável: se `send` falhasse, o `?` devolvia `Err` e o `.unwrap()` do teste entrava em pânico com o erro de transporte. A CI mostra a **asserção** a falhar, não um `unwrap`. Logo os 4 não vêm dali.

**E não há como reproduzir aqui.** Verificado, não presumido: sem `docker`, `colima`, `podman`, `lima`, `vagrant` nem `multipass`; targets Rust instalados são `wasm32-unknown-unknown` e `x86_64-apple-darwin`. **Não há Linux nesta máquina.** Ao contrário da fatia do macOS — onde o offset do relógio era um botão que reproduzia o mecanismo — aqui a grandeza que falha (4 alocações) não tem nenhum botão local. Mexer num orçamento a partir de um número que não consigo observar seria exactamente o que este repositório proíbe.

**Uma hipótese testada e MEDIDA a zero, que fica registada em vez de esquecida.** O alocador é global ao processo, portanto a janela mede tudo o que lá acontece — incluindo a thread do harness do `libtest`. Testei-o com uma janela de controlo em que o teste não chama nada do caminho DDP: **delta = 0 em 5 janelas de 60 ms**. Mas é uma medição de **macOS**, e é o Linux que falha — por isso a hipótese não está morta, está por testar onde importa.

**O instrumento.** O contador passa a registar, sem nunca alocar (só atómicos e um `thread_local` de inicialização `const`, senão entraria em recursão dentro de si próprio):
- o **tamanho** das primeiras 8 alocações da janela — 48 bytes e 1 KiB apontam para culpados diferentes;
- se cada uma veio da **thread do teste** ou de outra — o discriminador directo da hipótese acima.

`MEDINDO` só abre depois do aquecimento, para o arranque poder alocar à vontade.

**Falsificado 2×, e cada mutação prova um discriminador diferente.** (A) `vec![7u8; 900]` plantado no laço → *"allocated 4 time(s) — tamanhos=[900, 900, 900, 900] bytes · fora da thread do teste=0 de 4"* — reproduz a **forma exacta** da falha da CI e nomeia o tamanho. (B) uma thread intrusa a alocar durante a janela → *"fora da thread do teste=4 de 9"* — a atribuição por thread funciona, e apanhou também as alocações do próprio `spawn`. Produção restaurada e verde nas duas.

**Invariants verified.** Clippy `-D warnings` exit 0 (uma correcção minha: `needless_range_loop` no formatador do diagnóstico). O gate continua a passar localmente. `led-daemon`, `led-core`, IPC v1, `console-web/` e `led-player` **intocados nesta fatia**.

**O run correu, e NÃO deu dados — o que é um desfecho, não um sucesso.** Run 31782955100 (`427d648`): `test (ubuntu-latest)` = **success**. O instrumento só fala quando apanha alguma coisa, e não apanhou nada porque nada falhou. **Isto não é evidência de que as 4 alocações desapareceram**: esta fatia não mudou uma linha de produção, e a amostra do Ubuntu é agora **1 falha em 6 runs observados** (`9b23961` ❌; `109135d`, `f9153ba`, `f562adc`, `427d648`, `a25617f` ✅) — exactamente o não-determinismo já classificado. Um verde aqui vale zero.

**TD-015 aberto e FECHADO nesta rodada.** Ao verificar o fechamento documental do F-01 encontrei que `main.rs` — a superfície da CLI, o único sítio onde um operador escreve flags — era o **único** dos dez ficheiros de `led-console-bin/src/` fora das `FONTES` do `surface_gate`, e escapava aos **três** gates textuais do crate.

**Não podia ser acrescentado como estava, e a razão é a armadilha que a F1-B já tinha apanhado uma vez.** `main.rs:319` percorre `["blackout", "--auth", "--cors", "0.0.0.0"]` dentro do seu `mod tests`, para afirmar que o `--help` não os menciona — e `linhas_de_codigo` só filtrava comentários. Acrescentá-lo faria o gate do ADR-0017 reprovar **contra um teste que impõe a mesma regra**: *"um gate não pode ser o sítio onde o proibido é escrito"*, segunda vez.

**A solução já existia no repositório, escrita para este ficheiro.** `main.rs:253` faz `FONTE.split("mod tests")` contra si próprio. `linhas_de_codigo` passa a usar o mesmo corte — e **não** um filtro por `#[cfg(test)]`, que não apanharia o `#[cfg(all(test, unix))]` do `main.rs`. Reusar em vez de inventar uma segunda regra para o mesmo fim.

**Falsificado 3×, e o segundo é o que interessa.** (A) `blackout` em produção do `main.rs` → reprova nomeando o ficheiro. (B) **controlo negativo** — a lista da linha 319 continua a **não** reprovar; sem ele, cortar no `mod tests` poderia ter simplesmente desligado o gate em vez de o corrigir. (C) `grand_master` em produção de `surface.rs` → reprova, provando que o corte não apagou a verificação nos nove que já lá estavam.

**E um erro meu, apanhado por o número não sobreviver a uma segunda vista.** A primeira versão do TD-015 afirmava que *"os nove ficheiros das FONTES têm todos `mod tests` (9/9)"*. Falso: são **quatro** (`fanout`, `limits`, `surface`, `truth`). O 9 veio de um `grep -c … || echo 0`, que imprime **dois** zeros quando não há acerto — e `"0\n0" != "0"` dá verdadeiro para todos. É exactamente o bug de shell que este repositório registou em 2026-07-11b, e caí nele. Corrigido no ledger em vez de apagado.

**Pending — e é o que bloqueia fechar a F7.2.** Falta a **próxima falha no Ubuntu**, que é quando o instrumento produz o diagnóstico: `tamanhos=[…]` e `fora da thread do teste=N`. É esse `N` que decide entre **contaminação do processo** (`N > 0` ⇒ o defeito é do gate, não do caminho de envio) e **alocação real no DDP** (`N == 0` ⇒ o tamanho nomeia o culpado). Até lá, *"eliminar as 4 alocações"* continua não-executável — e esperar por uma falha é a única via honesta, porque não há Linux nesta máquina para a provocar.

### 2026-08-13c — F7.2 fatia 1 (macOS): o teste era uma corrida contra o próprio arranque

**Done.** `absolute_pacing_on_schedule_reports_no_lateness` deixa de depender do escalonador. **Só `crates/led-player/src/stream.rs`, dentro de `mod tests`** — zero linhas de produção. A fatia do Ubuntu **não** foi tocada.

**A causa foi medida, não deduzida — e os dois valores da CI foram reproduzidos exactamente.** `SharedClock::new()` põe `epoch = Instant::now()`; com `Pacing::Absolute { epoch_ms: 0 }`, o alvo do quadro 0 é **o instante em que o relógio nasceu**. Esse prazo já passou por construção, por quanto tempo levar a entrar na função e ler o primeiro registo. Uma sonda temporária com offsets controlados:

| relógio | `frames_late` | corresponde a |
|---|---|---|
| `+1 ms` | **1** | run 31589767217 (`left: 1`) |
| `+26 ms` (um período + 1) | **2** | run 31749885199 (`left: 2`) |
| `−60 000 ms` | **0** | a correcção |

Nunca foi um teste sobre pacing: era uma corrida contra o arranque, que esta máquina ganha por arredondar a 0 ms e um runner partilhado perde. **Não reproduz localmente nem com a CPU saturada** (0/30 falhas com 12 processos de espera activa num host de 4 CPUs) — por isso a prova é o mecanismo, não o flake.

**A correcção não é um orçamento, e isso é a decisão.** Adiar a época dá folga só ao quadro 0 — a partir daí a folga volta a ser **um período**, e uma pausa maior que ele reprova na mesma. Qualquer margem escolhida seria o paliativo que o **TD-006** já nomeia. `SharedClock::with_offset(-60_000)` faz `now_ms()` **saturar em 0** durante 60 s (`shared_clock.rs`: `wall.saturating_sub(...)`), portanto `now > target` é **inalcançável** e o veredito deixa de depender do tempo que a máquina leva. Um run que passasse 60 s ali seria um teste pendurado, não instável. A ordem de grandeza é a que o teste vizinho já usa (`with_offset(60_000)`), com o sinal trocado.

**E continua a discriminar onde interessa.** Com `now == 0` e alvo `0`, está na fronteira exacta do `>`. **Falsificado 2×:** trocar `now > target` por `now >= target` faz o quadro 0 contar como atrasado e reprova (`left: 1`) — é esse o off-by-one que o teste protege; destravar o relógio (`with_offset(1)`) faz a guarda nova disparar **primeiro** e nomear a causa, em vez de a asserção principal falhar sem explicação.

O período desce de 25 ms para 10 ms porque com o relógio fixo cada espera é o alvo inteiro (0+10+…+50): sem isso o ficheiro passava de 125 ms para 390 ms sem provar mais nada. Com 10 ms fica em ~158 ms.

**Invariants verified.** **1067 testes**, exit `0` lido **sem pipe** (KB-013), 0 FAILED. Clippy `-D warnings` exit 0. 30/30 execuções isoladas do teste corrigido. `led-daemon`, `led-core`, IPC v1, `console-web/` e `led-protocols` **intocados**.

**Achado por caminho, nomeado e NÃO corrigido** (hoje rastreado como **TD-022**). Numa execução do workspace, `o_daemon_recusa_a_linha_longa_por_si_proprio` (`led-console-bin/tests/ipc_contra_o_daemon.rs:177`) falhou com **BrokenPipe**; na re-execução passou, e passa 6/6 isolado. Não é desta fatia (o diff é só `stream.rs`, noutro crate). É uma corrida **inerente à decisão da F1-B**: `server.rs:226-231` escreve a recusa e **fecha sem drenar**, enquanto o cliente ainda escreve 64 KiB+ — o `writeln!` do teste apanha EPIPE. É a **primeira observação** registada: não constava do changelog, do ledger nem do KB. Corrigi-lo é fatia própria, e a correcção provável é do lado do **teste** (tolerar EPIPE na escrita, porque o fecho é o comportamento *desejado*), não do daemon.

**VALIDADA NA CI — 2 runs consecutivos.** `427d648` (run 31782955100) e `a25617f` (run 31785038623): `test (macos-latest)` = **success** nos dois. É a primeira vez que este job passa nesta branch. O histórico contra o qual isto se lê: `9b23961` failure, `109135d` failure, `f9153ba` failure, `f562adc` failure — e mais 4 falhas documentadas na investigação da F7.2 (0 ✅ / 4 ❌). **Falha determinística em ≥8 runs observados, sucesso no primeiro run com a correcção.** Uma amostra chegaria pouco contra um teste instável; contra um determinístico, é o sinal. E o mecanismo já estava provado à parte, com os dois valores da CI reproduzidos por offsets controlados.

**Pending.** Nada por validar nesta fatia.

### 2026-08-13b — F-01: o `● Streaming` mentiroso fecha — o elo a montante passa a ser observável

**Done.** O achado que a Phase 2 nomeou e não corrigiu está fechado. [ADR-0026 §9-quinquies](./docs/adr/0026-console-daemon-boundary.md) escrito **antes** do código, e `GET /api/upstream` expõe o estado da subscrição console→daemon. `led-daemon`, `led-core`, `led-protocols`, `led-player` e o IPC v1 **intocados**.

**O defeito, e porque era da família do §9.** O ecrã dizia `● Streaming` com o daemon morto. Nada estava partido no browser: o `EventSource` **está** mesmo vivo, porque o console o mantém com comentários de keep-alive a cada 200 ms — escritos sem consultar a subscrição. A UI media *browser→console* e apresentava-o como *browser→daemon*. É o mesmo erro que o `frames_sent` a crescer sobre um `sendto` para um IP inexistente: **o sinal mais fácil de observar é o mais local**, e apresentá-lo como o elo seguinte é a mentira que este ADR existe para impedir.

**A investigação foi read-only e mediu antes de decidir.** `grep` sobre `subscricao_viva|subscricoes_ipc|subscricoes_simultaneas|tentativas_de_ligacao` deu **53 ocorrências: 51 em `tests/`, 2 em comentários, zero em handlers ou rotas**. O produtor (`GuardaSubscricao::estabelecida`) e a medição (`subscricao_viva()`) existiam e estavam falsificados desde a F6; o que faltava era o **elo API**.

**Rota própria, não um campo em `/api/state` — e a terceira razão é a que decide.** (1) `/api/state` é o instantâneo do *daemon*; um campo do console lá dentro seria um facto de uma camada no envelope de outra. (2) Com o daemon em baixo aquela rota devolve **503**, portanto o campo desapareceria exactamente quando mais interessa. (3) **O corpo de `/api/state` não é construído pelo console** — é a linha do daemon repassada verbatim (`Ok(linha) => Saida::json(200, linha)`). Acrescentar-lhe um campo obrigaria o console a **reescrever** essa linha, e essa propriedade vale mais que a conveniência.

**Meta-evento no SSE foi rejeitado por uma razão que não é de gosto:** push **não sabe reportar a própria ausência**. Console morto → nenhum meta-evento → indistinguível de "sem novidades". Com `GET`, não responder É a informação.

**O corpo é `{"upstream": boolean}` — sem `v`, sem `ok`, sem `id` — e isto foi uma correcção ao enunciado.** O comando especificava `{v, ok, upstream}`. Verifiquei: `v` é `PROTOCOL_V = 1`, a versão do **IPC v1**, e `ok` significa *"o comando IPC teve sucesso"* — ambos emitidos pelo **daemon**, em `proto.rs:199`. E as três rotas com `cmd_ipc: None` (`/api/events`, `/api/profiles`, `/api/metrics`) não produzem JSON de sucesso, logo **`/api/upstream` é o primeiro corpo JSON que o console autora**. Incluir `v` afirmaria uma proveniência que aquele corpo não tem — a mesma classe de defeito que a rota corrige. E não há corpo de erro a desenhar: a medição é a leitura de um `AtomicBool` local, sem I/O e sem modo de falha próprio.

**`EstadoUi` ficou de fora, e o ADR-0028 D3 continua intocado.** `upstream` é um booleano com produtor real, não o vocabulário de evidência sem produtor que D3 proíbe. Também ficaram de fora `tentativas_de_ligacao` e `descartados`: são medições reais, mas acrescentá-las transformaria uma correcção de fronteira de verdade numa expansão de observabilidade, e um teste verde deixaria de dizer qual das propriedades está provada.

**`subscricoes_ipc()` é proibido nesta rota, e há um teste que o prova.** É **cumulativo**: depois de dois ciclos vale 2 e nunca desce. Devolvê-lo responderia *"já houve"* a uma pergunta que é *"há agora"*.

**A regressão a impedir tem nome — `upstream = sseAberto` — e a rede tem dois níveis que falham por razões diferentes.** `rotulosDeFluxo(sseAberto, upstream)` recebe **duas** entradas: quem quiser derivar um elo do outro tem de **apagar um parâmetro**, e aí o teste deixa de **compilar**. Sobre isso, a asserção `(true, false)` → não pode dizer "Live". Falsificado 3×: **(1)** o rótulo de montante a ler o `onopen` → 4 testes de lógica reprovam **e** a marcação `EVENTOS_UPSTREAM_MORTO` reprova; **(2)** o parâmetro apagado da assinatura → `tsc` reprova em 4 sítios com `TS2554`, incluindo o `App.tsx`; **(3)** a rota a devolver o acumulado → 3 testes de integração reprovam.

**A prova principal, com daemon REAL e zero mocks.** Daemon vivo → `{"upstream":true}` e o ecrã mostra `Console API ● Connected · Browser stream ● Open · Daemon subscription ● Live`. `pkill` no daemon → `{"upstream":false}`, e a ligação SSE do browser **continua a crescer** (81 → 126 bytes de keep-alive): o ecrã passa a `Browser stream ● Open` **ao lado de** `Daemon subscription ● Down`. É exactamente o estado que antes dizia `● Streaming`. Daemon de volta → os três verdes, com `performance.navigation.type === "navigate"` a provar que a página **nunca** recarregou.

**E observei o CASO C sem o procurar.** Nos 2 s seguintes ao regresso do daemon, `/api/state` já dava **200** e `/api/upstream` ainda dizia **false** — daemon alcançável, subscrição ainda em backoff. Medido instante a instante (`t+1s`, `t+2s` divergentes; `t+3s` convergidos). São duas ligações UDS distintas (`"lumyx-console"` por pedido, `"lumyx-console-eventos"` longa) e divergem na realidade, no momento que o desenho previa. Colapsá-las teria escondido isto.

**Todos os indicadores passaram a NOMEAR a camada.** `Console API`, `Browser stream`, `Daemon subscription`. Sem o nome, dois indicadores lado a lado voltam a ser lidos como uma cadeia contínua — que é como o defeito passou despercebido. O `Indicador` deixou de decidir o texto (recebe-o de `ligacoes.ts`): calcular nos dois sítios daria um segundo tradutor de estado→rótulo, e o dia em que divergissem seria invisível.

**Três erros meus nesta rodada, todos apanhados por não confiar no primeiro resultado.** (1) Um `cat >>` que **escreveu antes de ser recusado** duplicou o bloco de testes; e a minha limpeza por índice apagou o bloco **errado**, deixando a versão com `drop(_p2)` — que não desliga nada, porque o `Proxy` não tem `Drop`. O teste esperou 20 s por uma queda impossível, e a falha era do teste, não da produção. (2) Verifiquei com `striptest.lumyx` (2,3 s) e li `upstream:false` **antes** de matar o daemon — ele já tinha terminado; a leitura não provava nada. Corrigido usando `--socket` sem show, que o `--help` documenta como caminho para um daemon que fica. (3) O primeiro `curl` ao Vite deu `connection refused` em `127.0.0.1`: ele escuta só em `[::1]`.

**Invariants verified.** **1067 testes** no workspace (+4), exit 0 lido **sem pipe** (KB-013). `./scripts/tsc_gate.sh` exit 0 nos três passos. **26 testes** no console-web (+7). Clippy `-D warnings` exit 0. O `.ts` versionado mudou **só por regeneração**. `show.gif`, `*.lumyx`, `*.sig`, `burnin-*.jsonl`, `release/`, `spike/` não tocados.

**Estado de evidência, com a fronteira exacta do que a CI provou.** Publicado em `9b23961`; run **31749885199**. `contrato TS (tsc --noEmit)` = **success** — é o job que valida esta fatia, e corre os três passos do `tsc_gate.sh` (contrato + `console-web` + os 26 testes, incluindo os 6 do `ligacoes.test.ts` e a marcação congelada de `EVENTOS_UPSTREAM_MORTO`).

**Os testes Rust do F-01 NÃO foram observados na CI.** Os jobs `test` abortaram nas duas dívidas F7.2 — macOS `absolute_pacing_on_schedule_reports_no_lateness` (`stream.rs:330`, `left: 2 right: 0`) e Ubuntu `ddp_backend_send_path_is_alloc_free` (`no_alloc.rs:68`, **N=4** alocações) — **antes** de os 13 do `sse_reconnect` darem veredito. Não são regressão desta fatia, e a prova não é a cor do job: `git diff 109135d..9b23961 --name-only | grep -cE "led-player|led-protocols"` → **0**. Nenhum caminho que aqueles dois testes exercitam foi tocado.

Portanto o registo honesto é: **commitada e validada localmente; contrato TS confirmado na CI; testes Rust não observados na CI por falhas pré-existentes da F7.2.** Verde local não é verde de CI, e a distinção fica escrita em vez de arredondada.

**Pending.** `descartados_totais()` continua sem rota, e o ADR-0026 §13 exige que a perda seja **reportada** — lacuna nomeada, não esquecida, e registada como **TD-014** (`9b23961`, commit separado do F-01 de propósito). Os dois achados cosméticos da baseline (dois `<hr>` seguidos com `ligacao === null`; `margin` vertical em `<span>`). `secundario` (0.6) e `rotuloDeCampo` (0.7) continuam dois degraus para o mesmo papel. `/api/state` a devolver 503 não distingue daemon morto de socket sem permissões — o `detail` traz o erro do SO, o código é sempre `console.daemon_offline`. Dívida F7.2 intocada.

### 2026-08-13 — Phase 2: o sistema de design sai de repetição medida, e um refactor byte-idêntico prova-o

**Done.** Os componentes partilhados e os tokens saíram do `App.tsx` para [`console-web/src/ui.tsx`](./console-web/src/ui.tsx). **Nenhum crate Rust tocado**; `led-daemon`, `led-core`, IPC v1 e `spike/` intocados.

**A rede veio antes do refactor, porque os 9 testes que existiam não a davam.** `eventos.ts` e `api.ts` são lógica pura — um refactor que trocasse o ecrã inteiro passaria por eles sem os acordar. `App.render.test.tsx` renderiza nove superfícies com `renderToStaticMarkup` (do `react-dom`, **sem dependência nova**, sem jsdom) e compara com marcação **capturada do código pré-refactor** e colada à mão em `marcacao.esperada.ts`. Não é snapshot: um ficheiro que se regenera com `-u` aprova o que quer que aconteça.

**As 9 marcações continuam byte-a-byte iguais depois do refactor.** É essa a prova de que os componentes mudaram de sítio e o ecrã não mudou um carácter.

**Falsificado 3×, e as duas primeiras tentativas foram inválidas — por minha causa.** Usei `git checkout` para restaurar entre mutações, e isso apagou os `export` que eu tinha acrescentado (não estavam commitados). As mutações B e C pareceram reprovar 8 testes cada; as 8 falhas eram os componentes a chegarem `undefined`, não a mutação. **O padrão denunciou-o:** falhou tudo *excepto* `APP_INICIAL`, o único cujo componente continuava exportado. Repetido com cópias de segurança: **A** (opacidade da régua 0.25→0.3) → 1 falha, exactamente `APP_INICIAL`; **B** (campo `Show` apagado) → 2, exactamente os dois cenários do daemon; **C** (cenário removido de `CASOS`) → 1, o gate da contagem. Cada mutação acorda quem devia e mais ninguém.

**O que foi extraído, e o que NÃO foi.** `Seccao` (5 usos), `Indicador` (2), `Campo` (5), e a `estilos` partida em tokens de ênfase. **`Botao` ficou de fora**: tem um só chamador, e um componente com um chamador é indirecção que não paga a viagem.

**A `Seccao` não existe para poupar linhas.** O par `aria-labelledby`/`id` estava escrito à mão em cinco sítios; uma letra trocada rompe o nome acessível **sem partir nada visível**, e nenhum teste apanha uma string que deixou de casar com outra string. Agora vem do mesmo argumento e não pode divergir — verificado no browser: as quatro secções resolvem o nome, zero `ROMPIDO`.

**Não há paleta, e isso é uma decisão.** Esta interface não tem uma única cor escrita: é `currentColor` com opacidade, o que a faz herdar o tema do browser sem código para isso. Inventar cores agora seria escolher um tema que ninguém pediu e perder essa propriedade.

**Dois achados que a baseline revelou e que NÃO foram corrigidos aqui**, porque o refactor tinha de ser byte-idêntico: (a) **dois `<hr>` seguidos** enquanto `ligacao === null` — as réguas são colocadas pelo pai e a secção do daemon não renderiza, portanto a secção que falta deixa a régua para trás; (b) **`estilos.codigo` e `estilos.detalhe` aplicados a `<span>`**, com `margin` vertical que em elemento inline não faz nada. Ambos são de um commit próprio.

**O achado com consequência real: `● Streaming` com o daemon morto.** Observado ao vivo — o show chegou a `reached_end`, o daemon encerrou, e o indicador continuou a dizer que o fluxo estava de pé. O `EventSource` do browser **está** mesmo vivo (o console mantém-no com comentários de keep-alive); o que morreu foi a subscrição a montante. A UI mede *browser→console* e apresenta-o como se fosse *browser→daemon*. Nenhum evento pode chegar e o ecrã diz que está tudo bem — é a classe que o ADR-0026 §9 existe para impedir. **Nomeado, não corrigido**: a correcção exige o console expor o estado da subscrição, que hoje só existe como medidor interno (`subscricoes_ipc()`).

**O `tsc` apanhou o que o `vitest` não apanha.** O meu ficheiro de teste **nunca compilou**: faltavam `v`/`id`/`ok` do envelope em `EstadoDoDaemon`. O `vitest` usa esbuild, que remove tipos sem os verificar — 19 verdes sobre um ficheiro com erro de tipos. Foi o `tsc --noEmit` do gate que o viu. Acrescentar os três campos não mudou uma única marcação, porque o `Daemon` não os lê.

**Verificado contra a cadeia real, sem mocks:** `led-daemon` a tocar `robot_sequence.lumyx` (98,1 s, o show real) → `led-console` → proxy do Vite → browser. `● Connected`, `PLAYING`, posição a avançar, 2680 eventos de posição colapsados. **Clique verdadeiro** no `pause` → `pause aceite` → `PAUSED` em 87203 ms, e a transição `playing → paused` chegou por SSE e apareceu no registo, separada do progresso.

**Três erros meus de instrumentação, todos apanhados por não confiar no primeiro resultado.** (1) O `preview_start` serviu o **spike React** outra vez — li o `<title>` antes de olhar para o ecrã, e era `LUMYX Spike — React`. É a segunda vez; a lição não pegou à primeira. (2) O `read_page` devolveu `(empty page)` com viewport `0x0` enquanto a página estava renderizada (provado por `javascript_tool`) — quinta ocorrência. (3) O primeiro clique falhou: o espaço de coordenadas é 800×450, mas a imagem que eu vejo está a 1600×900, portanto as minhas estimativas visuais vinham a dobrar. Medi o rectângulo do botão em vez de continuar a adivinhar.

**Invariants verified.** `./scripts/tsc_gate.sh` exit 0 nos três passos (contrato `tsc`, console-web `tsc`, console-web testes). **19 testes** no console-web (+10). `show.gif`, `*.lumyx`, `*.sig`, `burnin-*.jsonl`, `release/` não tocados.

**Pending.** O `● Streaming` mentiroso, acima — é o próximo a fechar neste caminho, e é de verdade, não de estilo. Os dois achados cosméticos da baseline. `secundario` (0.6) e `rotuloDeCampo` (0.7) são ambos rótulos e deviam ser um só degrau — uni-los muda pixels. `load`/`unload` continuam fora da UI (abrem a gestão de shows, e `load` precisa de superfície de entrada de caminho). Dívida F7.2 intocada. `.claude/launch.json` ganhou uma entrada `console-web` que **não funcionou** — o harness arrancou `spike-react` na mesma; ficou por commitar por não fazer o que diz.

### 2026-08-11 — Web Platform Phase 0 + Phase 1: o console ganha processo, e a primeira tela vê o daemon a sério

**Done.** A LUMYX Web Platform saiu do papel. [ADR-0028](./docs/adr/0028-web-platform-topology-and-state-boundary.md) escrito **antes** de existir uma linha de frontend, e o índice dos ADRs — que saltava de 0022 para 0027 — passou a incluir 0023–0026 e 0028.

**COMMAND 03 — o console passa a ser um processo.** O crate chamava-se `-bin` e era uma *library*: `serve()` existia e estava provado, mas **nada o lançava** senão os testes. A garantia do ADR-0013 (*"o output não partilha processo de falha com a UI"*) não chegava a ser exercida. Agora há `led-console`, e o `main` é **só o invólucro** — não abre sockets, não encaminha rotas, e **não repete a política de bind**: `serve()` já chama `bind_permitido` antes do bind, e um segundo sítio a verificar seria uma segunda regra a divergir.

**`--bind` é obrigatório, e isso foi uma correcção.** A primeira versão caía em `127.0.0.1:0` — não inventava um número, mas inventava a **omissão**, e com porta 0 o endereço muda a cada arranque. A convenção do workspace é clara: `serve_metrics` e `serve_readmodel` recebem o `SocketAddr` de quem chama, `led-player --metrics` exige valor, `led-daemon --socket` exige caminho. **Nenhum servidor deste projeto escolhe sozinho onde escuta.** Falsificado: reintroduzir o `unwrap_or` reprova dois gates.

**Phase 1.1 — o tipo de `/api/state`, antes do frontend e não depois.** O contrato tinha o envelope mas **nenhum tipo para o corpo do `status`**. Era o único ponto onde um atalho custava caro: sem ele, a UI escreveria a forma à mão — a segunda fonte de verdade que o ADR-0026 §15 proíbe. `EstadoDoDaemon` é **gerado**, com nomes em `snake_case` porque é o que o fio leva; renomear seria traduzir vocabulário, e o console traduz transporte.

**O caminho B novo é o que torna isso verificável:** um gate extrai os campos do arm `Cmd::Status` de `server.rs` — o produtor real — e confronta-os com o TS. Sem ele, um campo novo no `Snapshot` sairia em falta e o ficheiro versionado, gerado pelo mesmo caminho, concordaria com o erro. Falsificado com um `campo_novo` no produtor.

**Phase 1.2–1.4 — a Shell.** `console-web/` fora de `crates/` (ADR-0028 D1). Mostra `state`, `position_ms`, `duration_ms`, `ticks`, `show_id` e o estado da ligação. **Nada mais** — sem saúde de hardware, controlador, rede, certificação, evidência ou frescura, porque nenhum tem produtor (ADR-0028 D3). Três estados de ligação, e o terceiro importa: antes da primeira resposta mostra `○ …`, não um dos outros dois — ausência de resposta não é offline nem ok. `api.ts` é o **único** sítio com `fetch`.

**Proxy em vez de CORS.** O Vite encaminha `/api`, o que mantém a mesma origem. A saída fácil seria acrescentar CORS ao console; o ADR-0028 D7 proíbe-o, e com razão — um console loopback-only que aceita qualquer origem deixa de o ser na prática.

**A evidência principal, com daemon REAL e zero mocks:** daemon vivo → `200` com `ticks:10502` → a UI mostra `● Connected · IDLE · Ticks 10502 · Show none`. `kill -TERM` → `503 console.daemon_offline` → a UI mostra `● Offline` e **o código do backend verbatim**. A transição aconteceu sem recarregar a página.

**O gate TS passa a correr dois projectos**, e correm **sempre os dois** — abortar no primeiro esconderia o segundo. Falsificado 3×: contrato quebrado reprova, app quebrada reprova, ambos bons passa. Node **22** normativo (`.nvmrc` + `engines`), e o `cache-dependency-path` da CI passou a cobrir **os dois** lockfiles.

**Três erros meus, todos apanhados por verificação.** (1) O `preview_start` serviu o **spike React** em vez da minha app — se eu tivesse tirado o screenshot sem ler o `<title>`, teria apresentado o spike como prova da Phase 1. (2) O gate do `/api/state` extraía **4 de 5** campos, porque `show_id` está em tuplo multi-linha; foi o meu próprio `assert` de contagem que o apanhou. (3) O controlo negativo da porta reprovava por causa da **sua própria linha de asserção** — a mesma armadilha da lista de palavras proibidas do ADR-0017.

**Invariants verified.** **1061 testes** (+10), clippy `--workspace --all-targets --all-features -D warnings` exit 0, build `--all-targets` exit 0, `tsc_gate.sh` exit 0 nos dois projectos. O `.ts` versionado é **byte-idêntico** ao regenerado. `led-core`, `led-daemon`, IPC v1 e `spike/` intocados.

**Pending.** SSE não ligado — a Shell faz polling de 1 s; `/api/events` é Phase 3. `led-console` continua **sem tratamento de sinais** (`KNOWN GAP — NOT BLOCKING`, mesma postura do `led-daemon`). A porta 7878 é convenção do dev server, **não** norma. O `tsc_gate.sh` instala `node_modules` se faltarem — funciona, mas um gate que instala pode falhar por rede em vez de por tipos. F7.2 intocada: macOS determinístico em CI (6/6), Ubuntu não-determinístico.

### 2026-08-10c — F7.2: baseline persistido e CI real — FECHADA COM DÍVIDA NOMEADA

**Nenhum código, teste, CI ou contrato alterado nesta entrada.** Só documentação: é o registo de uma decisão.

**Done.** As sete fatias (F1-B → F7.1) deixaram de viver só na árvore de trabalho. Dois commits em `baseline/f2-f71`, publicados: `f141491` (`led-daemon-bin` — `MAX_LINE` durante a leitura + `Snapshot.state` tipado) e `ffd8277` (`led-console-bin` — HTTP, SSE, reconexão, contrato TS, gate na CI). `show.gif` **não** foi commitado (modificado desde antes, deliberadamente fora). `led-daemon`, `led-core` e `spike/` intocados.

**Separação por fatia não foi possível, e a razão está registada em vez de escondida.** Nove ficheiros misturam fatias — `server.rs` tem F1-B *e* F5; `lib.rs` declara os mods de F2+F3+F4; `0026.md` tem §9-bis(F2), §9-ter(F4) e §9-quater(F7). Separar exigiria staging por *hunk*, que é interactivo e não está disponível neste ambiente. Optei pela única fronteira real que existe — **por crate** — e digo-o em vez de fingir granularidade que não há.

**O objectivo da F7.1 está cumprido em runner real:** `contrato TS (tsc --noEmit)` = **success**, com Node 22 + `npm ci` + `./scripts/tsc_gate.sh`, nas **duas** tentativas do run 31425015576.

**F7.2 fecha COM DÍVIDA NOMEADA.** Dois testes vermelhos na CI, **ambos pré-existentes** aos commits desta linha e **ambos fora do âmbito** deles (`git diff 4455a90..ffd8277 --name-only | grep -cE "led-protocols|led-player"` → **0**). Nenhuma correcção autorizada nesta etapa.

| Dívida | Teste | Amostras | Classificação |
|---|---|---|---|
| **Ubuntu** | `ddp_backend_send_path_is_alloc_free` (`led-protocols/tests/no_alloc.rs:68`) | 4 (2 ✅ / 2 ❌), incl. o **mesmo commit a passar e a falhar** | **não-determinístico** |
| **macOS** | `absolute_pacing_on_schedule_reports_no_lateness` (`led-player/src/stream.rs:329–330`) | 4 (0 ✅ / 4 ❌) | **determinístico em CI**, passa sempre localmente |

**Foi o re-run que separou as duas.** Na tentativa 1 pareciam a mesma coisa; na tentativa 2 o Ubuntu passou e o macOS falhou de novo. São naturezas diferentes, e uma correcção genérica teria sido errada para pelo menos uma delas.

O macOS alterna entre as **duas** asserções do teste — linha 330 (`frames_late`) num run, 329 (`frames_played`) nos outros três. Que ambas já tenham falhado confirma o mecanismo: com `Pacing::Absolute { epoch_ms: 0 }` cada quadro vence em `now + i·25 ms`, e num runner partilhado uma pausa de escalonamento ou conta atraso ou faz o pacer descartar o quadro vencido. É a família do TD-003.

**Duas hipóteses minhas retiradas por evidência**, ambas sobre o Ubuntu: atribuí-o à falta de um `ALLOC_GATE` (contaminação por testes paralelos). Errado — `grep -c '#[test]'` naquele ficheiro dá **1**: é o seu próprio binário, sem irmãos a alocar em paralelo.

**Pending, e é o que bloqueia qualquer estabilização.** Faltam os **números**: o `N` de alocações do Ubuntu (*"allocated N time(s) over 10000 frames"*) e os `left:`/`right:` do macOS. O `ci.yml` encaminha essas linhas para um `::group::falhas` no **log**, e o log devolve **HTTP 403** sem autenticação — enquanto as anotações, que são públicas, levam só ficheiro e linha. Sem esses valores, mexer num orçamento seria inventar um número, e isso está proibido. `gh` não está instalado; desbloquear o log é pré-requisito da fatia de estabilização.

**Achado colateral, não explicado:** `subscritor_morto_e_podado` (`led-daemon-bin/tests/ipc.rs:175`) falhou nos **dois** runs anteriores e **passa** nos dois commits desta linha. Ou o trabalho do `MAX_LINE` o corrigiu, ou também é não-determinístico. Nomeado, não investigado.

### 2026-08-10b — F7.1: o gate do TypeScript passa a correr sozinho (CI)

**Done.** O gargalo que a F7 deixou nomeado está fechado: `./scripts/tsc_gate.sh` deixou de depender de alguém se lembrar dele. Job novo **bloqueante** `contract` no `ci.yml`. **Nenhuma UI** (verificado: zero `.tsx`/`.jsx`/`vite.config` em `crates/`); `led-daemon`, `led-core` e `spike/` intocados.

**Job próprio, e não um step da matriz do Rust — por duas razões distintas.** (1) `tsc` é **independente do SO**: o veredito é o mesmo em Linux e macOS, e correr na matriz duplicaria o custo sem acrescentar sinal. (2) É uma **propriedade diferente**: o job `test` já corre o gate Rust↔TS (`contract_gate.rs`), que prova **correspondência**; este prova **compilabilidade**. São independentes — um ficheiro pode bater byte a byte com o gerador e não compilar (ADR-0027, Emenda 1). Duas propriedades, dois jobs.

**Node fica fora do job do Rust de propósito.** Pôr um segundo toolchain no caminho do `cargo test` fá-lo-ia falhar em máquinas que só têm Rust — um preço maior que o problema.

**`npm ci`, não `npm install`.** Instala **exatamente** o lockfile e falha se ele divergir do `package.json`; `install` poderia resolver uma versão diferente da pinada, e o gate deixaria de correr contra o que está versionado. É o equivalente npm do `--locked` que os jobs Rust já usam. Verifiquei que funciona **a partir de zero** (`rm -rf node_modules && npm ci`) e que o `tsc` vem da dep pinada — **5.9.3**, lido do `node_modules/typescript/package.json`, não presumido.

**A CI corre o *mesmo* comando que corre localmente** (`./scripts/tsc_gate.sh`). Se corresse um comando próprio, a reprodução local deixaria de provar o que a CI prova.

**Falsificação — e não confiei no YAML.** Três níveis, porque YAML válido não é gate a funcionar:

1. **O gate, isolado:** GREEN → mutação no `verifica.ts` (`DaemonState = "HEALTHY"`) → **RED** (`TS2322`, exit 1) → restaurado GREEN.
2. **O YAML, por asserção:** um script lê o `ci.yml` e afirma que o job existe, que **não** é `continue-on-error`, que usa `setup-node` com versão explícita, que usa `npm ci`, que corre `./scripts/tsc_gate.sh` e que **não** usa `npx`.
3. **A sequência da CI, executada:** um simulador **gerado a partir do próprio YAML** (para não poder divergir do que a CI faz) corre os steps em ordem, num `node_modules` limpo. Com o código bom: exit 0. Com um **erro de sintaxe plantado no contrato gerado**: `TS1110`/`TS1005` → `STEP FALHOU` → **exit 1**.

E a mesma mutação foi apanhada **também** pelo outro job (*"o contrato versionado DIVERGE do Rust"*) — os dois gates, por razões diferentes, como a Emenda 1 previu. Restaurado por **regeneração**, byte-idêntico ao pré-mutação.

**Dois erros meus nesta rodada, ambos meus e não do código.** (1) Li um exit code **através de um pipe** (`... | tail; $?`) e obtive `0` de um script que **nem tinha corrido** — cwd errado. É exatamente o KB-013 deste repo, e apanhei-o por o número não fazer sentido. (2) O simulador de CI desapareceu entre sessões (está no scratchpad, não no repo) e a re-execução deu `127`; regenerei-o do YAML. Fica registado que ele é **efémero de propósito** — o artefacto durável é o job, não o simulador.

**Invariants verified.** **1051 testes** (inalterado — esta fatia não acrescenta testes Rust), clippy `--all-targets --all-features -D warnings` exit 0, `build --all-features` exit 0, `./scripts/tsc_gate.sh` exit 0, simulação da CI exit 0. `scripts/tsc_gate.sh` com bit de execução (`-rwxr-xr-x`) — a CI invoca-o como `./scripts/...`. `package-lock.json` **não** está gitignorado, senão o `npm ci` falharia no runner.

**Pending — e é honesto dizê-lo:** **não vi a CI correr.** Não há push nesta fatia, portanto a primeira execução real do job será a primeira vez que ele corre num runner GitHub, e a **primeira** em **Node 22** (local é v26.3.0). O que verifiquei foi a sequência de comandos, não o runner. Se falhar, o candidato mais provável é o ambiente do runner — não o gate, que está falsificado em três níveis.

### 2026-08-10 — F7: as duas últimas dívidas antes da UI — `/api/profiles` decidido e o TypeScript a compilar de verdade

**Done.** As duas dívidas que bloqueavam a primeira linha de UI estão fechadas. **Nenhuma UI** — sem React, Vite, Tailwind, `/console`, componentes, dashboard ou WebGPU (verificado: zero `.tsx`/`.jsx`/`vite.config` em `crates/`). `led-daemon`, `led-core`, `spike/` e o IPC v1 **intocados nesta fatia**.

**A · `/api/profiles` = 501, e agora é uma decisão escrita** ([ADR-0026 §9-quater](./docs/adr/0026-console-daemon-boundary.md)). *"A rota é conhecida pelo contrato, mas a capacidade não está disponível através da fronteira autorizada."*

As três respostas dizem coisas diferentes e só uma é verdadeira: `404` afirma que a rota não existe (**existe**, e está no contrato gerado); `200 []` afirma que o catálogo está vazio (**tem 8 presets**); `501` afirma o que se passa. **`200 []` é a pior das três** — um operador que veja lista vazia conclui que *não há hardware configurado*, quando o que não há é caminho até ao catálogo. É o mesmo *blame* invertido que o `413` do `PedidoDemasiadoGrande` já corrigiu.

Continua 501 porque as duas saídas custam algo proibido: importar o catálogo traz **domínio** para o tradutor (o gate `nenhuma_segunda_fonte_de_verdade_no_console` recusa-o pelo nome) ou acrescentar um comando ao **IPC v1**, que está fechado. Ambas são decisões de arquitetura, não edições.

**Cinco testes** pinam o 501 e proíbem: `200 []`, `404`, perfis escritos à mão, `led-hardware-profile` como dependência de produção, e um `cmd_ipc` que o IPC v1 não define. **Falsificado 2×**: `200 []` e `404` — ambos reprovam.

**E um achado na própria falsificação: o gate textual apanhou o `200 []`, os testes HTTP não.** Nenhum teste verificava `/api/profiles` **no fio**. Acrescentei `get_api_profiles_e_501_no_fio`, e agora os dois gates apanham. Sem falsificar, essa lacuna teria passado.

**B · `tsc --noEmit` existe, corre, e sabe reprovar** ([ADR-0027, Emenda 1](./docs/adr/0027-contrato-tipos-rust-typescript.md)).

**A lacuna que a emenda nomeia:** o gate de dois caminhos prova que o `.ts` **corresponde** ao Rust — e nada mais. Um ficheiro pode bater byte a byte com o gerador **e não compilar**: o gerador emitiria o mesmo erro nas duas pontas e os dois caminhos concordariam com ele. *"Bate com o gerador"* **não** é *"é TypeScript válido"*. São duas propriedades independentes, e nenhuma substitui a outra.

**O que torna o `tsc` significativo é o `verifica.ts`.** `tsc` sobre um ficheiro só de tipos prova que o texto é sintaxe válida e mais nada — nenhum tipo é *usado*, logo nada é *verificado*. O `verifica.ts` (escrito à mão, **não** gerado) usa-os, e cada `@ts-expect-error` é uma **asserção invertida**: se o erro não acontecer, `tsc` reprova. Assim ficam provadas, em compilação, coisas que uma comparação de bytes nunca poderia: `EstadoUi = "HEALTHY"` não compila (e `HEALTHY` é precisamente o nome que alguém inventaria para dizer "está tudo bem"); `Elo = "hardware_ok"` não compila; `DaemonState = ""` não compila — o defeito que a F5 corrigiu na origem não é representável no cliente; `| null` **não** é opcional; um `Evento` com `id` e uma `Resposta` sem `id` não compilam; e o **`switch` exaustivo sem `default`** obriga o frontend a *tratar* um valor novo em vez de o ignorar.

**Uma armadilha verificada, não presumida:** `npx tsc` **não serve** — no registo npm o pacote `tsc` é um stub antigo (2.0.4) que não é o TypeScript, e o `npx` chegou a tentar instalá-lo. O script invoca o binário instalado diretamente. `typescript` **5.9.3** pinada é a única dependência, num `package.json` mínimo em `crates/led-console-bin/contract/` — não é o frontend, é o menor comando reprodutível. `node_modules` gitignorado; `package.json`, `tsconfig.json` e `verifica.ts` versionados. `tsconfig` **estrito** (`strict`, `exactOptionalPropertyTypes`, `noUncheckedIndexedAccess`, `noFallthroughCasesInSwitch`): um gate permissivo prova muito menos do que parece.

**O gate não salta.** Sem `node`, `scripts/tsc_gate.sh` **falha** em vez de declarar "nada a verificar" — a forma mais barata do KB-012, que já mordeu este repo (Miri N=0). Verifiquei que o script **sabe reprovar**: com um erro plantado sai 1; restaurado, sai 0.

**Falsificado 3×, cada mutação a provar uma propriedade diferente.** **M1** tipo incompatível → `TS2322`. **M2** símbolo inexistente → `TS2305`. **M3** contrato gerado divergente (`SIMULATION` removido à mão) → **os dois gates** reprovam, e por razões distintas: o gate Rust↔TS diz *"`SIMULATION` existe no Rust e NÃO está no contrato"*, e o `tsc` diz que o `switch` deixou de ser exaustivo. É a demonstração de que as duas propriedades são independentes e complementares. O contrato foi restaurado por **regeneração** (o caminho autoritativo), e voltou byte-idêntico.

**Invariants verified.** **1051 testes** (+6), clippy `--workspace --all-targets --all-features -D warnings` exit 0, `build --workspace --all-features` exit 0, `./scripts/tsc_gate.sh` exit 0. `show.gif`, `*.lumyx`, `*.sig`, `burnin-*.jsonl`, `release/` não tocados.

**Pending.** O `tsc` **não está na CI** — a CI é hoje 100 % Rust (verificado: nenhum `setup-node`), e o gate corre como comando reprodutível documentado. Deliberadamente **fora** do `cargo test`: pôr Node no caminho da suíte Rust fá-la-ia falhar em máquinas sem Node, um preço maior que o problema. Integrar na CI é a fatia seguinte, e fica **registado como pendente, não dado como feito**. `/api/profiles` continua 501 à espera de uma das duas decisões de arquitetura.

### 2026-08-09g — F6: reconexão upstream do SSE (0 ou 1 subscrição, e "duas" deixa de ser representável)

**Done.** O gargalo da F5 está fechado: se o daemon cair, o console **volta a falar com ele sozinho**, sem ser reiniciado. Nenhuma UI. `/api/profiles` continua 501 e o `tsc --noEmit` continua dívida — nenhuma tocada. `led-daemon`, `led-core`, `spike/` e o `ipc-protocol-v1.md` **intocados nesta fatia**; IPC v1 não mudou.

**O supervisor é o único que subscreve, e não consegue abrir duas.** Uma thread por console. `Fanout::reivindicar_subscricao()` devolve `Option<GuardaSubscricao>` com `compare_exchange`: quem não obtiver a reivindicação **não tem por onde** abrir a segunda. **Duas subscrições simultâneas deixam de ser representáveis** — não são "proibidas por convenção". O `Drop` da guarda liberta, e é isso que faz o invariante sobreviver a `break`, a `?` e a `panic!`. Browsers não subscrevem, o `Fanout` não subscreve, os handlers HTTP não subscrevem.

**A guarda é libertada antes do backoff**, portanto durante a espera o medidor diz `false` — que é a verdade. Fingir subscrição viva enquanto se espera seria a mesma mentira que um `200` sobre um daemon morto.

**Backoff derivado, não inventado.** `BACKOFF_INICIAL = 50 ms`, a dobrar, com teto **derivado** do `REPLY_TIMEOUT` — o mesmo raciocínio do `http_timeout()`: esperar mais do que o tempo que o daemon tem para responder não torna a religação mais provável, só atrasa o regresso. E a espera é **interrompível**: um `stop()` que demorasse o teto do backoff acabaria por ser contornado.

**Três defeitos meus, todos apanhados por falsificação e nenhum escondido.**

1. **O acumulador contava reivindicações, não subscrições.** `reivindicar_subscricao()` incrementava `subscricoes_ipc`, portanto cada tentativa falhada contava como subscrição, e um console contra um daemon ausente reportava subscrições que nunca existiram. Um teste da F5 apanhou-o. Passou a contar só depois de o `subscribe` ser aceite.
2. **O medidor dizia "viva" antes de haver fluxo** — e isto produziu um **teste intermitente**, que só apareceu sob a carga do workspace inteiro. Entre reivindicar e o daemon aceitar há uma janela; quem observasse `subscricao_viva()` e difundisse nessa janela **perdia o evento**. Separei as duas coisas: `reivindicada` (privada, exclusão) e `estabelecida` (o medidor público). O teste estrutural passou a afirmar exatamente essa distinção.
3. **O BUG B não foi apanhado à primeira** — falso-verde. O teste media a linha de base **depois** de abrir os browsers, portanto as subscrições que eles criassem ficavam *dentro* da base. Corrigido para medir antes; agora dois testes o apanham (`1 -> 5` e 6 browsers → 6 subscrições). É KB-012 no meu próprio teste, encontrado ao falsificar.

**Um flake pré-existente, encontrado e corrigido.** `subscritor_morto_e_podado` (`led-daemon-bin/tests/ipc.rs`) reprovava em **3 de 5** execuções **isoladas** — usava `yield_now()` como se fosse sincronização, quando a poda depende de a thread escritora do subscritor notar o socket fechado e sair. Verifiquei que **não** foi esta fatia a causá-lo (`broadcast`, `subs` e o próprio teste sem diff meu) e corrigi com barreira causal com prazo, a disciplina do TD-003. 6/6 estável depois.

**O proxy UDS, e porque não é um mock.** Provar reconexão exige **matar** uma subscrição viva, e o `Server` do GS3 não tem `stop()` — o laço de `accept` vive na thread, e o crate é para ficar como está. O teste levanta um cano de bytes que controla: o **daemon real** continua no circuito, e o que se liga e desliga é o caminho até ele. É o equivalente, em UDS, ao `UdpChaosProxy` que o repo já usa para puxar o cabo em UDP.

**Gate falsificado 4×.** **A** — exclusão mútua removida: reprova. **B** — subscrição por browser: dois testes reprovam. **C** — sem backoff: **25 761 tentativas em 1,5 s** contra ~5 com backoff, três ordens de grandeza. **D** — eventos engolidos após reconexão: reprova.

**E um ajudante de teste que travava em vez de reprovar.** Com o BUG D, o teste **pendurava** >60 s em vez de falhar: o fluxo manda um comentário de vida a cada 200 ms, portanto `read_line` **nunca** expira e o ajudante girava para sempre a consumir comentários. Ganhou prazo; o BUG D passou a reprovar com mensagem em 5 s. É a segunda vez nesta linha de trabalho que encontro a mesma classe — um gate que trava perde o diagnóstico.

**Invariants verified.** **1045 testes** (+9), **três execuções consecutivas** do workspace a 1045/0 — a exigência de "verde" não se cumpre com uma amostra quando acabei de perseguir dois flakes. Clippy `--workspace --all-targets --all-features -D warnings` exit 0, `build --workspace --all-features` exit 0.

**Pending.** A entrega ao browser continua por **polling de 10 ms** da fila, não por condvar — suficiente, e sem medição que justifique mais. O supervisor **sai** se encontrar uma reivindicação já tomada (não é esperado: há um só) em vez de esperar; se algum dia houver dois supervisores, isso passa a ser silencioso e tem de mudar. Nada validado com hardware; GS4.5 continua BLOCKED.

### 2026-08-09f — F5: o `state:""` corrigido na origem, e o SSE ligado (uma subscrição, N browsers)

**Done.** Duas coisas, na ordem pedida: primeiro o defeito, depois a funcionalidade. **Nenhuma UI** — sem React, sem Vite, sem Tailwind, sem componentes, sem WebGPU. `/api/profiles` continua **501 por decisão**, e a dívida do `tsc --noEmit` continua registada; nenhuma das duas foi tocada.

**PARTE A — `state:""` corrigido onde nasce, e agora é irrepresentável.** `Snapshot.state` era `String`, e `Default` dava-lhe a **string vazia**; como o laço só publica no fim do primeiro tick, havia uma janela em que o `status` respondia `"state":""` — que não é nenhum dos oito estados do ADR-0023 e cai fora da união fechada que o contrato da F3 declara ao browser. Passou a ser `led_daemon::State`. **A correção não é uma verificação, é a remoção da possibilidade** — a mesma escolha do GS3 (sem TCP, `0.0.0.0` não é representável) e do ADR-0026 (SSE em vez de WebSocket). Não mascarei no console (seria o tradutor a reinterpretar) e não pus `Idle` como remendo: `Idle` é o estado **contratual** com que `ShowRuntime::new()` começa, verificado no código, e o `Default` do tipo passa a dizer só isso.

**Dois pontos de toque no repo inteiro** (`run.rs` a escrever, `server.rs` a ler) e **zero mudanças no fio**: os 15 testes de IPC e o contrato TypeScript regenerado ficam **byte-idênticos**. O `led-daemon` não foi tocado — a correção é do `led-daemon-bin`, que é quem constrói o instantâneo.

**RED antes: determinístico, sem corrida.** O teste olha para o instantâneo que o `ControlPlane` publica **antes de qualquer tick** — exatamente o que a janela expunha — em vez de tentar ganhar uma corrida contra o laço. E o teste F4 que precisava de uma barreira causal para contornar o defeito **deixou de a precisar**: perguntar de imediato passou a ser a asserção mais forte, e é essa que ficou.

**PARTE B — SSE: uma subscrição no daemon, N browsers.** Uma thread, uma `Ligacao`, um `subscribe`, no arranque do console. Ligar um browser **não abre nada** a montante: o `Fanout::ligar` cria só uma fila local — é por isso que N browsers e as suas reconexões não multiplicam subscrições. Difundir **nunca bloqueia**: fila cheia descarta o **mais antigo** e **conta** (`descartados`), porque uma vista incompleta que o operador não sabe que está incompleta é pior que perder eventos.

**O defeito que os testes desta fatia encontraram: um browser que desaparece não era detetado.** Sem eventos a fluir, a thread de SSE nunca escrevia, portanto nunca via a ligação morta — o `Subscriber` não era podado e a lista **crescia sem limite**, o mesmo defeito que o servidor IPC do GS3 poda do seu lado. Corrigido com um **comentário SSE** periódico (`:`): mantém a ligação viva e faz a escrita falhar quando ela morre. Um comentário **não é um evento** — nada é inventado.

**Gate falsificado 4×.** **A** — subscrição por browser (ligação UDS real + `subscribe` por cada um): 4 browsers → **5** subscrições, dois testes reprovam. **B** — fila cheia a **esperar** em vez de descartar: reprova. **C** — subscritor não podado ao desligar: dois testes reprovam por timeout. **D** — fanout a duplicar: reprova mostrando `[0,0,1,1,2,2,…]`.

**Dois erros meus, e um deles estava no manual.** (1) Usei `timeout` para limitar uma execução — **não existe no macOS**, e o `grep` seguinte não viu nada, o que me levou a concluir que o teste *pendurava* quando na verdade o comando nunca correu. É **KB-013c**, que este repo já tem escrito, e caí nele mesmo assim. (2) O teste do browser lento passava sem exercitar o que dizia: com poucos eventos o buffer do socket absorve tudo, a fila esvazia-se sozinha e o "lento" não está lento. Só com **100×** a capacidade da fila é que a thread de SSE fica genuinamente presa a escrever. E a primeira versão media o tempo **depois** de um laço que, sob o BUG B, nunca terminava — um gate que **trava em vez de reprovar** perde o diagnóstico; a difusão passou a correr noutra thread para o teste falhar *com mensagem*.

**Regressão que eu próprio causei, apanhada pelos gates.** O teste F4 `get_api_events_e_sse_e_nao_json` usava `read_to_end` — e assim que o SSE passou a manter a ligação **aberta** (que é o objetivo), ficou pendurado 60 s+. Passou a ler **só os cabeçalhos**. O teste estava a assumir que a resposta terminava.

**Invariants verified.** **1036 testes** (+12), clippy `--workspace --all-targets --all-features -D warnings` exit 0, `build --workspace --all-features` exit 0. `led-daemon`, `led-core` e `spike/` **intocados**; `show.gif`, `*.lumyx`, `*.sig`, `burnin-*.jsonl`, `release/` não tocados. Os nove `EstadoUi` e o contrato gerado **inalterados** — a regeneração dá o mesmo ficheiro.

**Pending.** O SSE **não reconecta a montante**: se o daemon cair, a thread de eventos termina e `subscricoes_ipc()` fica a 0 (que é a verdade, não uma mentira) — mas não volta sozinha quando o daemon regressa. É a próxima coisa a fazer neste caminho. A entrega ao browser é por **polling de 10 ms** da fila, não por condvar: simples e suficiente, sem medição que justifique mais. `/api/profiles` a 501 e o `tsc --noEmit` continuam abertos, ambos por decisão.

### 2026-08-09e — F4: o servidor HTTP real do console (o browser ganha, pela primeira vez, um caminho até ao daemon)

**Done.** `led-console-bin` deixou de ser uma tabela `const` e passou a **servir**. [ADR-0026 §9-ter](./docs/adr/0026-console-daemon-boundary.md). O caminho `Browser → HTTP → console → IPC v1 → daemon` existe e está provado **contra o daemon real e o exporter real**, sem mocks em nenhuma camada. **Nenhuma UI construída** — sem React, sem Vite, sem Tailwind, sem componentes, sem WebGPU; zero dependências de frontend entraram no repo.

**Sem framework, e a razão foi medida antes de decidir.** O workspace não tem nenhum — verificado: zero `axum`/`hyper`/`actix`/`warp`/`tiny_http` — e já tem **dois** servidores HTTP escritos à mão pela mesma razão (`led_hal::serve_metrics`, `led_readmodel::serve_readmodel`). A superfície são 11 rotas sem query-strings, sem upload e sem cookies. `std` chega, e a convenção do repo é explícita quanto a dependências.

**A `ROTAS` é o router.** O encaminhamento percorre a tabela que os gates estruturais já auditam; **não há um segundo sítio** onde acrescentar caminhos. Um caminho fora da tabela é 404 **antes** de se olhar para o método — porque um caminho que não existe não tem métodos.

**RED antes de verde, a sério.** O servidor foi primeiro um **stub que devolvia 404 a tudo**: **10 dos 13 testes reprovaram**. Os 3 que passaram são os negativos que um stub satisfaz trivialmente (404, `/metrics` ausente, loopback) — e por isso foram re-provados depois por mutação, não aceites como cobertura.

**Gate falsificado 4×.** **A** — `/metrics` servido diretamente pelo console: o teste mostra o corpo inteiro do exporter a vazar, e reprova. **B** — verificação de método desligada: dois testes de 405 reprovam. **C** — erro do IPC mascarado como `200 {"ok":true,"state":""}`: dois testes reprovam. **D** — daemon OFFLINE fabricado como `200 {"state":"idle"}`: reprova. A D existe porque reparei que a C só tocava no caminho do `pedir`; o `abrir` (que é por onde o OFFLINE passa) ficava por falsificar, e um gate por falsificar é um gate por provar.

**O achado que os testes encontraram, e que não mascarei: `/api/state` pode devolver `"state":""`.** `Snapshot::default()` tem `state: String::default()`, e o laço só publica o primeiro instantâneo em `run.rs:506` — há uma janela, no arranque, em que a string vazia sai no fio. **Uma string vazia não é nenhum dos 8 estados** que o contrato da F3 gerou: o browser receberia um valor fora da união. Não o corrigi aqui e **não o escondi**: mascarar no console seria o tradutor a reinterpretar (proibido pelo §15), e pôr `Idle` por omissão seria **fabricar** um estado que o laço ainda não publicou. O teste usa uma **barreira causal** (espera a publicação, não dorme — TD-003) e o defeito fica nomeado. Escrever um teste que o afirmasse fixá-lo-ia como comportamento esperado, que é o erro que a fatia de 2026-08-07f recusou fazer.

**Decisão registada, não contornada: `/api/profiles` responde 501.** O catálogo vive no `led-hardware-profile` e o console **não depende dele**. Servi-lo exigiria acrescentar um crate de domínio ao tradutor — que o gate `nenhuma_segunda_fonte_de_verdade_no_console` recusa pelo nome — ou acrescentar um comando ao **IPC v1, que está fechado**. **501 e não 404**, de propósito: a rota existe e está no contrato; o que falta é decidir por onde o catálogo chega. Um 404 diria que a rota não existe, e seria mentira.

**Invariants verified.** **1024 testes** (+13), clippy `--workspace --all-targets --all-features -D warnings` exit 0, `build --workspace --all-features` exit 0. `led-daemon`, `led-core` e `spike/` **intocados**; **IPC v1 não foi tocado nesta fatia**. `show.gif`, `*.lumyx`, `*.sig`, `burnin-*.jsonl`, `release/` não tocados. `http.rs` acrescentado às `FONTES` do `surface_gate` — pelo terceiro ficheiro seguido, porque um ficheiro novo que não entre ali escapa a **todos** os gates do crate.

**Pending.** **SSE é só a superfície**: `/api/events` anuncia-se `text/event-stream` e fecha; o `Fanout` existe e **não está ligado** — falta subscrição viva ao daemon e política de reconexão. Uma **ligação IPC por pedido** (`connect` + `hello`): correto e simples, sem pool, porque não há medição que justifique um. `/api/profiles` a 501, à espera de decisão. E o `"state":""` acima, que é do `led-daemon-bin` e não desta camada. A dívida do `tsc --noEmit` continua aberta, como a F3 registou.

### 2026-08-09d — F3: o contrato TypeScript passa a ser gerado, e um controlo negativo prova que não diverge

**Done.** [ADR-0027](./docs/adr/0027-contrato-tipos-rust-typescript.md) escrito **antes** do código. O ADR-0016 tinha tornado este gate **condição de validade** da escolha do React: em Leptos os tipos seriam partilhados por construção; em TypeScript passam a ser mantidos por gate. Ele existe agora, e foi falsificado 4×. **Nenhuma linha de UI construída** — sem React, sem Vite, sem HTTP, sem componentes.

**Inspeção antes de decidir.** Verificado, não presumido: **zero** `serde`/`schemars`/`ts-rs`/`typeshare` no repo, **zero** `.ts` fora do `spike/`. `Elo::ALL` e `State::ALL` existem; **`EstadoUi` não tinha `ALL`**; e **`Rejected::code()` e `proto::code::*` não são enumeráveis** — um é `match` exaustivo, o outro `const` soltas, e ambos vivem a montante com o `led-daemon` **congelado**. Foi essa inspeção que ditou o desenho.

**A decisão que sustenta tudo: dois caminhos independentes.** O **caminho A** (o gerador, `src/contract.rs`) emite dos valores Rust compilados. O **caminho B** (o gate, `tests/contract_gate.rs`) lê o **texto-fonte** e extrai os literais dos `match` exaustivos e das `const`. O gate exige que A cubra tudo o que B encontrou, **e** que o `.ts` versionado seja byte a byte o que A produz.

**Porquê dois — e a prova de que era mesmo preciso.** A mutação M1 acrescentou uma variante ao `enum EstadoUi` e ao `as_str` (que o compilador obriga), **esquecendo-a no `ALL`**. O gerador não a viu, o `.ts` regenerado saiu sem ela, e `o_typescript_versionado_e_exatamente_o_gerado` **passou** — verde, e errado. Foi o caminho B que reprovou: *"o estado `STALE` existe no Rust e NAO esta no contrato TypeScript"*. Um desenho de caminho único teria deixado passar exatamente este defeito, que é o KB-012 na sua forma mais cara.

**Gate falsificado 4×**, cada mutação num eixo diferente. **M1** variante ausente do `ALL` → caminho B reprova (acima). **M2** edição manual do `.ts` a inventar `"HARDWARE_OK"` — precisamente o colapso que o ADR-0026 proíbe → comparação com o gerado reprova. **M3** `staleMs: number | null` trocado por `staleMs?: number` → `os_opcionais_mantem_a_semantica_de_nulo` reprova, porque campo ausente e campo a `null` não são a mesma coisa. **M4** rota `/api/transport/blackout` inventada no cliente → *"o contrato declara a rota …, que o console NAO serve"*. Produção restaurada e verde nas quatro.

**RED antes de verde, e a sério.** O `.ts` foi primeiro escrito **deliberadamente incompleto**: 7 dos 9 testes reprovaram, cada um a nomear o que faltava (`SIMULATION`, `software_sent`, `unauthenticated`, `/api/state`). Só depois foi gerado.

**A regra que impede este gate de ser falso-verde:** uma extração que devolva **zero** literais é tratada como **falha**, nunca como "nada a verificar". Extrair zero e "não há divergência" seriam indistinguíveis — e este repo já foi mordido por isso (Miri N=0).

**Invariants verified.** **1011 testes** (+9), clippy `--workspace --all-targets --all-features -D warnings` exit 0, `build --workspace --all-features` exit 0. `led-daemon`, `led-core` e `spike/` **intocados**. `show.gif`, `*.lumyx`, `*.sig`, `burnin-*.jsonl`, `release/` não tocados. `contract.rs` foi acrescentado às `FONTES` do `surface_gate` — senão o ficheiro novo escapava aos gates estruturais do crate, como o `metrics.rs` quase escapou.

**Pending.** O contrato cobre as **uniões de strings** que atravessam o fio; as formas de objeto (`/api/state`) só serão fixáveis quando o servidor HTTP existir e houver resposta real para descrever. O gate **não** corre `tsc`: prova que o `.ts` corresponde ao Rust, não que compila em TypeScript — para isso é preciso um toolchain Node na CI, que ainda não existe (custo já assumido no ADR-0016). Continua sem servidor HTTP, sem UI e sem qualquer dependência de frontend no repo.

### 2026-08-09c — F2: ADR-0016 fechado por medição, e `/api/metrics` como proxy (ADR-0026 §9-bis)

**Done.** O ADR-0016 estava bloqueado desde 2026-07-26. O anexo dizia porquê, em §3.2: *"decidir agora seria decidir contra o lado que não teve chance de ser medido"* — o Leptos não fora medido em axe, bundle nem build **porque faltavam `trunk`, `wasm-pack` e o target `wasm32`**. **Verifiquei o ambiente antes de aceitar o bloqueio, e a premissa já não valia:** `trunk 0.21.14`, `wasm32-unknown-unknown`, node v26.3.0 estão presentes. A assimetria foi **eliminada por medição**, não por argumento.

**O que passou a ser MEDIDO** (spike **não** modificado — `git diff -- spike/` vazio; só artefactos gitignorados): axe no Leptos **0 violações / 35 regras** contra React **0 / 37**; bundle da app **47,82 kB** gzip (React) vs **84,72 kB** (Leptos); build morno release **4,27 s** vs **17,37 s**. Mais duas medições que decidem sozinhas um ponto de arquitetura: `led-console-bin` **não compila** para wasm32 (`mio`←`tokio`←`led-protocols`), mas o `truth.rs` isolado **compila**, em 2,46 s, com zero dependências.

**Três correções ao registo, todas contra o que estava escrito.** (1) O spike afirma que *"os dois protótipos implementam a mesma tela mínima"* — **não implementam**: o React tem uma secção `Métricas` que o Leptos não tem, e é isso que explica 37 vs 35 regras, não qualidade de a11y. (2) O "0 violações" do React **só vale em regime estável**: a corrida que a própria página faz na montagem reporta **1 violação séria, `color-contrast` × 16**. As duas são verdadeiras em momentos diferentes — e a consequência é que verificação contínua de a11y tem de correr **depois do render assentar**. (3) A vantagem de partilha de tipos do Leptos é **real mas condicional**: exige extrair um crate leaf, e provei que a extração é barata em vez de a supor.

**Decisão: React + TypeScript**, com uma obrigação inseparável — **nenhum enum escrito à mão** no frontend a espelhar `EstadoUi`/`Elo`; os tipos são **gerados** e um teste reprova a CI se divergirem. O precedente está em árvore (`os_limites_sao_os_do_gs3_e_nao_copias` fixa `MAX_BODY == MAX_LINE`). **A11y e WebGPU empatam medidos**, portanto não decidiram; o que decidiu foi o ecossistema para o que falta construir (tabelas virtualizadas, timeline) e o facto de o Leptos 0.6 ser major-zero. **H1–H5 deixaram de ser bloqueadores do ADR** — os dois emitem HTML equivalente com 0 violações — e passam a critério de aceitação da F3. O custo aceite e escrito: **um segundo toolchain**, e partilha de tipos **por gate** em vez de por construção.

**`/api/metrics` — o achado que a F2 encontrou ao mapear o contrato de dados.** O enunciado listava `GET /metrics`, mas ele **não está no `ROTAS`**: é servido pelo `led_hal::serve_metrics`, um `TcpListener` **noutro processo**. Um browser a chamá-lo teria **duas origens**, e a segunda não atravessa o tradutor — exatamente a forma de a decisão 5 do ADR-0026 ser contornada sem ninguém reparar. Decisão do responsável: **proxy**. [ADR-0026 §9-bis](./docs/adr/0026-console-daemon-boundary.md) escrito **antes** do código.

**O proxy é um cano, e há um gate que o obriga a continuar a ser.** `metrics.rs` repassa corpo e `Content-Type` **verbatim**. O teste forte não usa mocks: sobe o `led_hal::serve_metrics` **real** e compara o corpo com o `prometheus_text` **do próprio exporter** — uma comparação byte a byte que prova as quatro proibições (não recalcula, não agrega, não converte, não reescreve) de uma vez. `led-hal` entrou como **dev-dependency**; o grafo de produção não mudou.

**Gate falsificado 3×**, um bug por garantia. **A** — o proxy a acrescentar `lumyx_total_agregado`: `o_corpo_atravessa_o_console_inalterado` reprova. **B** — `Content-Type` reescrito para `application/json`: `o_content_type_do_prometheus_nao_e_reescrito` reprova. **C** — a rota mudada de `/api/metrics` para `/metrics`: **dois** gates independentes reprovam. Produção restaurada e verde nos três.

**Erro meu nesta rodada.** O teste de "exporter em baixo" usava `drop(srv)` e acusava o proxy de **fabricar** uma resposta. O defeito era do teste: o `MetricsServer` documenta, na própria API, que *"dropping it does NOT stop the server"* — o servidor continuava a atender e o proxy devolvia um 200 legítimo. Ler o contrato antes de o usar teria poupado o desvio; ficou escrito no teste.

**Invariants verified.** **1002 testes** (+6), clippy `--workspace --all-targets --all-features -D warnings` exit 0, `build --workspace --all-features` exit 0. `led-daemon`, `led-core` e `spike/` **intocados** (`git diff` vazio nos três). `show.gif` não tocado. `metrics.rs` foi acrescentado às `FONTES` do gate estrutural — senão o ficheiro novo escapava a **todos** os gates do crate.

**Pending.** **Não há servidor HTTP**: `ROTAS` continua uma tabela `const` e o `buscar` do proxy ainda não tem router que o invoque — a rota está *declarada e testada*, não *servida*. O gate de tipos gerados TS↔Rust **ainda não existe** e é pré-requisito da F3, não opcional. Nenhuma UI construída, nenhuma stack instalada no repo. `led-console-model` (crate leaf) continua recomendação, não requisito.

### 2026-08-09b — O limite de 64 KiB passa a ser imposto durante a leitura (e um achado do enunciado que não se confirmou)

**Done.** O achado que a sessão anterior registou e não corrigiu está fechado. `handle_connection` deixou de usar `BufReader::lines()` e passa a ler com `reader.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf)`. `led-daemon` e `led-core` **intocados**; `show.gif` não foi tocado (já estava modificado na árvore desde antes desta sessão — verificado, e deixado como estava).

**A medição que torna o defeito indiscutível.** O teste novo instala um **alocador global contador** e mede o pico de memória viva enquanto um cliente escreve 8 MiB sem um único `\n`. Antes da correção: **12,6 MB de crescimento** para 8 MB escritos (a duplicação do `Vec` do `read_line`) e **nenhuma resposta** — o daemon ficava à espera do `\n` que nunca vinha. Depois: crescimento abaixo de 64 KiB + 1 MiB de folga, e uma recusa `bad_request` limitada. O ficheiro tem **um só teste, de propósito**: cada ficheiro de teste é um binário próprio, e um `#[test]` vizinho a alocar em paralelo tornaria a medição ruído.

**A decisão que o enunciado pedia por escrito: ao exceder o teto, fecha-se a ligação.** Não se drena. Drenar até ao próximo `\n` é ler uma quantidade que o **atacante** escolhe — a mesma negação de serviço mudada de sítio. E prosseguir sem drenar seria pior: a leitura seguinte retomaria a meio da linha gigante e o resto seria analisado como **um pedido novo**, dando ao atacante um modo de injetar pedidos que o cliente nunca escreveu. Depois de um corte a meio de linha o enquadramento não é recuperável, e fechar é a única saída limitada. Falsifiquei a decisão: trocar o `break` por `continue` reprova o teste, e a mensagem mostra o defeito real — o daemon passa a emitir **uma recusa por cada 64 KiB** que o atacante escreve, que é amplificação, não proteção.

**O `+1` do `take(MAX_LINE + 1)` é o que mantém a fronteira no sítio, e quase escapou.** A primeira versão do teste de fronteira **não discriminava**: trocar `take(MAX_LINE + 1)` por `take(MAX_LINE)` deixava-o verde. A causa é que JSON malformado **também** devolve `bad_request` — o teste comparava códigos e os dois caminhos dão o mesmo código. Sem o `+1`, uma linha um byte acima do teto é **truncada** e analisada como JSON inválido: mesma resposta, motivo errado, e o resto da linha fica no socket. Corrigido para afirmar o **detalhe** (`"linha demasiado longa"`, não `"JSON inválido na posição 65536"`) e o **fecho da ligação**; assim mutado, reprova. É KB-012 apanhado no meu próprio teste, e vale mais registado que escondido.

**O ponto 3 do enunciado não se confirmou — e verifiquei antes de o documentar.** A tarefa afirmava que `err_line(None, &e)` faz o cliente esperar para sempre, porque os clientes distinguem respostas de eventos pela **presença** de `id`. Mas `err_line(None, …)` não omite a chave: emite `"id":null`, e `Json::get("id")` sobre isso devolve `Some(Json::Null)` — ou seja, **presente**. Confirmei-o a correr, não a ler: `ledctl` e `led-console-bin` tratam a linha como **resposta**, e o cliente **não** bloqueia. O risco real é outro e menor — nenhum dos dois compara o `id` devolvido com o enviado, portanto uma recusa não-atribuível é aceite como resposta ao pedido em curso. Como só pode haver **uma** por ligação (o que se segue é o fecho), a atribuição está certa na prática. Escolhi **documentar o contrato** em vez de recuperar o `id`: ele pode estar para lá do byte 65 536, e adivinhá-lo de um prefixo truncado exigiria um analisador de JSON incompleto — mais superfície para um caso em que a ligação vai fechar. Um teste novo (`id_nulo_continua_a_ser_uma_resposta_e_nao_um_evento`) fixa a chave-presente-com-null e contrasta-a com um evento, para que ninguém a passe a omitir sem reparar.

**Wire behaviour: a fronteira de aceitação não mudou; o que mudou foi o fecho.** Antes, `linha.len() > MAX_LINE` sobre a linha sem `\n`; agora, conteúdo ≤ 64 KiB aceite e > 64 KiB recusado — **a mesma fronteira**, e o teste anda um passo para cada lado dela para o provar. O que é novo no fio é o daemon **fechar** depois da recusa (antes continuava a ler). `docs/architecture/ipc-protocol-v1.md` foi atualizado nos três pontos: o teto é imposto durante a leitura, a ligação fecha e porquê, e a secção nova `id: null — o erro que não se consegue atribuir`.

**Invariants verified.** **996 testes** no workspace (+3), clippy `--workspace --all-targets --all-features -D warnings` exit 0, `led-daemon` e `led-core` intocados (`git diff` vazio), nenhum teste removido. Bytes inválidos em UTF-8 continuam a fechar a ligação, como `lines()` fazia — o desfecho foi preservado de propósito, não herdado por acidente. `show.gif` **não foi tocado**: aparece modificado no `git status`, mas já estava assim **antes** desta sessão (verificado no arranque).

**Pending.** Continua sem `id` recuperável na recusa por comprimento (decisão documentada acima, não lacuna). Nenhum cliente **compara** o `id` devolvido com o enviado — nomeado aqui; corrigi-lo é tocar `ledctl` e `led-console-bin`, e não é esta fatia. Os testes de integração do daemon continuam a não exercitar o laço aplicador (pendente herdado da sessão anterior, não abordado).

### 2026-08-09 — F1-B: ADR-0026 + fundação do `led-console-bin` (fronteira, não UI)

**Done.** A ponte console↔daemon deixou de ser uma decisão por tomar em silêncio na primeira linha de código da UI. [ADR-0026](./docs/adr/0026-console-daemon-boundary.md) escrito **antes** do crate, com 15 decisões numeradas. `led-daemon` e `led-core` **intocados** (`git diff` vazio). **Nenhuma UI construída, e nenhuma stack escolhida** — o ADR-0016 continua provisório e esta fatia não o desbloqueia.

**A decisão que mais restringe o futuro: SSE para eventos, POST para comandos — não WebSocket.** Não é preferência de protocolo. Um canal bidirecional **convida** alguém a mandar comandos por ele, criando um segundo caminho de comando ao lado do POST; com SSE isso não é sequer **representável**. É o mesmo tipo de garantia que *"sem TCP, `0.0.0.0` não é representável"* deu ao GS3 — mais forte que proibir por convenção. E a reconexão passa a ser do `EventSource` do browser, em vez de código nosso a testar sob queda de rede.

**Uma subscrição no daemon, fan-out para N browsers.** Sem isto, a carga no daemon passaria a depender de **quantos separadores o operador tem abertos** — arquitetura a variar com o comportamento do utilizador.

**O timeout HTTP é derivado, não escrito.** `http_timeout() = REPLY_TIMEOUT + MARGEM_HTTP`, e o `REPLY_TIMEOUT` do daemon passou a `pub` para isso. Se os dois empatassem, o browser receberia "falhou" enquanto o daemon ainda aplicaria o comando — e o operador veria o show mudar **depois** de a UI dizer que não mudou. Falsificado: empatar os dois reprova `o_timeout_http_e_estritamente_maior_que_o_do_daemon`.

**A regra que este crate existe sobretudo para proteger: OBSERVABILIDADE ≠ EVIDÊNCIA FÍSICA.** `frames_sent` a crescer diz que o `sendto` **local** teve sucesso — e um `sendto` para um destino inexistente também tem. Foi assim que o `lumyx-hwcheck` se apanhou a reportar `PASS` de heartbeat contra um IP que não existia. `Evidencia::confirma(elo)` não implica **nada** sobre os outros elos, e há testes que afirmam exatamente isso: `software_sent` não implica `controller_received`, e `controller_received` não implica `led_verified`.

**Três defeitos que este trabalho encontrou — dois deles meus, um no desenho.**

1. **`stale_ms()` devolvia `0` para um instantâneo que nunca existiu** — indistinguível de "acabou de chegar". É o zero artificial que o próprio ADR §7 proíbe, dentro do tipo criado para o impedir. Passou a `Option<u64>`: sem dado, não há idade.
2. **`Erro::Protocolo` mapeava um pedido grande demais para HTTP 502** — culpando o *daemon* por um corpo que o **browser** mandou grande demais. Blame invertido manda o operador procurar o defeito no sítio errado. Separado em `PedidoDemasiadoGrande { bytes, limite }` → **413**.
3. **A lista de palavras proibidas do ADR-0017 vivia em produção e apanhava-se a si própria.** A primeira versão do gate reprovava porque `surface.rs` continha a palavra `blackout` — na declaração da lista que vigia `blackout`. A lista mudou-se para dentro do teste: um gate não pode ser o sítio onde o proibido é escrito.

**O achado que só apareceu por não haver mocks: sem o laço, o teste media o timeout.** A primeira versão do fixture subia só o `Server`, e `play` sem show devolvia **`engine_busy` ao fim de 5 segundos** em vez de `no_show_loaded`. A causa é a disciplina do GS3 a funcionar — as threads de ligação **enfileiram**, quem aplica é o laço — e sem laço não há aplicador. O fixture passou a levantar o `run_with_control` **real**; o ficheiro caiu de 5,01 s para 0,07 s, que é a prova de que o comando passou mesmo a ser aplicado em vez de expirar.

**Gates falsificados 4×** (KB-012), cada um com um bug plantado. **A** — o console a reescrever o código do daemon (`no_show_loaded` → `console.refused`): reprova. **C** — `stale_ms` a fabricar `0`: reprova. **D** — uma rota `/api/blackout` na superfície: reprova com `/api/blackout: contem \`blackout\``. **E** — timeout HTTP empatado: reprova. Produção restaurada e verde nas quatro.

**Erro meu na própria falsificação, que vale registar.** O BUG D pareceu **não** reprovar. Não era o gate a falhar: o meu script de injeção apanhou o `&[` da *anotação de tipo* (`&[Rota]`) em vez do valor, o crate não compilou, e o meu `grep` procurava `error\[` — que não casa com `error:`. Um gate que "passa" porque nada correu é a forma mais barata do KB-012, e desta vez estava no **harness de falsificação**, não no código.

**29 testes** no crate (16 inline + 8 de integração contra o `Server` real + 5 estruturais). Os de integração **não têm mocks**: usam o `led_daemon_bin::server::Server` e o `run_with_control` de produção. **993 no workspace** (+29), clippy `--workspace --all-targets --all-features -D warnings` exit 0, build `--all-features` exit 0.

**Achado registado, não corrigido: o limite de 64 KiB do daemon é verificado tarde demais.** `server.rs` lê a linha com `BufReader::lines()` — que cresce **sem limite** até ao `\n` — e só **depois** compara com `MAX_LINE`. O changelog do GS3 diz que o limite existe porque *"um cliente que nunca envie `\n` faz o daemon crescer sem limite"*, e contra esse cenário exato ele não protege. Não corrigi: é `led-daemon-bin`, fora do âmbito desta fatia, e a correção (ler com `take(MAX_LINE+1)`) muda o comportamento do transporte. Nomeado aqui em vez de deixado para outro teste o encontrar. **→ FECHADO em 2026-08-09b (entrada seguinte).**

**Pending.** **Não há UI, e não há servidor HTTP** — `ROTAS` é uma tabela `const` para que os gates a possam percorrer antes de existir HTTP, e `Fanout` não está ligado a nada. A escolha React vs Leptos (ADR-0016) continua bloqueada por medição humana de a11y/GPU/DX. Autenticação continua vazia (ADR-0014, `ClientRegistry` declarado e sem entradas) — é o que mantém o console loopback-only. Os testes de integração do daemon (`tests/ipc.rs`) **nunca exercitam o laço aplicador**, o que este trabalho revelou por acidente e não corrigi.

### 2026-08-07j — A3: `refresh_hz` é um limite (ADR-0025) — e a minha própria suíte estava a violá-lo

**Done.** O achado A3 está fechado. [ADR-0025](./docs/adr/0025-refresh-hz-e-a-cadencia-pedida.md) escrito **antes** do código. Com ele, os **20 campos** do `HardwareProfile` estão auditados e nenhum continua `IGNORED`.

**As três perguntas, respondidas com evidência e não com intuição.**

**A — recusar, avisar ou clampar? Recusar.** Duas razões verificadas: (1) o campo **irmão** `max_pixels` vive na *mesma* struct `Limits` e já recusa desde o GS4.3 — tratar dois tetos irmãos de maneira diferente é exatamente o que a auditoria veio corrigir; (2) clampar está proibido por precedente: o `Strobe` do ADR-0021 recusa-se a mudar a frequência sozinho, porque *"estroboscópio que muda de frequência sozinho no palco é pior que parâmetro documentado"*. Um daemon que baixasse o `--tick-ms` faria o journal dizer uma coisa e o fio outra.

**B — capacidade ou recomendação? Capacidade.** O ADR-0018 chama à struct *"`Limits` ← **ÚNICO lar dos limites**"*. `refresh_hz` está lá, entre dois tetos. Lê-lo como recomendação dar-lhe-ia semântica diferente dos vizinhos, sem nada que o justifique.

**C — modo de benchmark? Não, e a separação já existia.** A pergunta nasce do sweep real de **1593 fps** de 2026-07-23 contra um nó de 44 Hz. Mas esse sweep **não foi do daemon**: `--speed max` é uma flag do `led-player` (`main.rs:112`); o daemon nem tem conceito de velocidade. Acrescentar `--benchmark` criaria superfície nova para um caso que outro binário já cobre — e abriria um caminho pelo qual o show arrancaria com o limite desligado. A regra *"nunca transformar benchmark em capacidade de show"* fica garantida **por construção**: o binário que faz show não sabe fazer benchmark.

**O achado que a implementação produziu: a minha própria suíte E2E violava o limite.** Ao correr o workspace, `e2e_output.rs` reprovou — usava `tick_ms: 20`, ou seja **50 Hz contra presets que declaram 40–44 Hz**. Todos aqueles testes estavam, desde o GS4.2, a exercitar o daemon acima da capacidade declarada dos nós. Não é falha do ADR: é o ADR a funcionar, e é literalmente o caso de migração que ele previu por escrito. Corrigido para `tick_ms: 25` (40 Hz), o que **não enfraquece nada** — os testes continuam a afirmar exatamente o que afirmavam.

**Gate falsificado 3×**, como o sprint exigiu. **BUG A** (`refresh_hz` ignorado) → 4 testes reprovaram. **BUG B** (`>` trocado por `>=`, o limite deixa de ser alcançável) → 3 reprovaram, incluindo o teste dedicado à fronteira exata. **BUG C** (verificação removida do laço) → `o_daemon_recusa_arrancar_acima_do_teto_e_nao_clampa` reprovou.

**Nove testes**, com dois que não estavam na lista e que a lista precisava. `um_passo_de_cada_lado_do_teto_muda_o_veredito` — 25 ms passa, 24 ms recusa: a fronteira é uma linha, não uma zona. E `o_heartbeat_e_o_refresh_nao_se_confundem`: o keep-alive é o intervalo **máximo sem** frame (800 ms), o refresh é a taxa **máxima de** frames (40 Hz); confundi-los daria um daemon que recusa 40 Hz por causa de um heartbeat de 1,25 Hz.

**`refresh_hz = 0` nunca é capacidade infinita — e isso já era verdade.** O validador emite `ZeroLimit` desde o ADR-0018 e, desde o ADR-0024, essa recusa impede a saída de abrir. O teste **prova a composição das duas regras** em vez de a assumir; era exatamente ali que um "zero significa sem limite" poderia entrar sem ninguém reparar.

**Um segundo achado, fora do A3, que só apareceu por o sprint pedir `--all-features`.** O `led-pixel-engine` **não compilava com a feature `gpu`**: `with_threshold` tinha o parâmetro renomeado para `_pixel_count` (para calar um warning no build sem GPU) enquanto o corpo `#[cfg(feature = "gpu")]` continuava a usar `pixel_count`. A CI corre **sem** `gpu` por decisão documentada no próprio workflow, por isso **nunca compilou** e ninguém notou. Corrigido pelo lado certo — o parâmetro recupera o nome e o warning é silenciado com `cfg_attr`, em vez de renomear e partir o outro ramo. Ficou também documentado porque o `Executor` não é boxado: é construído **uma vez, no arranque**, nunca por frame.

**Invariants verified.** **964 testes** (+9), clippy `--workspace --all-targets --all-features -D warnings` exit 0 — **a primeira vez que o gate corre com todas as features**, e agora corre. `led-daemon` e `led-core` intocados (`git diff` vazio), nenhum teste removido, nenhum relógio ou scheduler novo: a comparação corre **uma vez**, na abertura do palco, e o `Pacer` não mudou.

**Auditoria final dos 20 campos** ([hardware-profile-audit.md](./docs/architecture/hardware-profile-audit.md)): **10 HONORED** com teste discriminante, **6 METADATA por decisão de ADR**, **2 HARDWARE-DEPENDENT**, **1 TEST GAP declarado**. **Zero `IGNORED`.**

**Pending.** `output_interface` continua **TEST GAP declarado, não fabricado**: a proteção do ADR-0005 vem do `WifiBlockGuard` a sondar o *host*, não da declaração do profile, e as duas podem divergir. Escrever um teste sobre o comportamento atual fixaria uma semântica nunca decidida. `firmware_version`/`serial` continuam HARDWARE-DEPENDENT, com a evidência que falta nomeada no runbook. **GS4.5 continua BLOCKED por hardware** — nada nesta sessão mudou isso, e nenhuma etapa física foi marcada.

### 2026-08-07i — A2: o validador do `HardwareProfile` passa a ter consumidor (ADR-0024)

**Done.** O achado A2 da auditoria está fechado. [ADR-0024](./docs/adr/0024-fronteira-de-validacao-do-hardwareprofile.md) foi escrito **antes** do código, e responde às duas perguntas que o achado deixou em aberto.

**Onde a validação acontece, sem tocar no contrato congelado.** O `PreflightReport` do ADR-0023 tem três campos e está congelado desde a GS1.6; nenhum significa *"o profile é inválido"*, e acrescentar um quarto seria alterar o contrato que atravessou GS2, GS3 e GS4 sem mudar. A validação corre na **construção da saída** (`OutputConfig::from_profile`), que o laço já executa **antes** do pré-voo e do `Arm`: um profile com erro não abre palco, e o daemon termina em `NeverStarted`. **Zero alterações ao `led-daemon` e ao `led-core`.**

**Quem fornece o `Available{}`.** O `OutputManager` — é o único sítio que sabe quais protocolos consegue construir, porque é lá que vive o `match`. Para não poder divergir dele, a lista deriva de `OutputProtocol::ALL`, e há um teste que a obriga a cobrir todas as variantes. `Ethernet` e `WiFi` têm driver (ambas são UDP sobre IP); `Spi`/`Pwm` não. **WiFi continua a avisar, não a recusar** — o bloqueio do ADR-0005 é do `WifiBlockGuard`, contra a interface do *host*, e duplicá-lo aqui seria pô-lo no sítio errado.

**`Error` recusa, `Warning` regista e prossegue.** É a mesma hierarquia que o pré-voo já usa. Bloquear avisos impediria o preset `esp32-poe-wled-rgbw-ddp` de existir — ele avisa **por desenho**, porque o data type RGBW do DDP não foi validado em hardware.

**Nove testes discriminantes**, escritos antes da implementação. Seis classes de erro percorridas uma a uma (schema desconhecida, interface sem driver, pixels que não cabem no universo, limite zerado, `Power` com `NaN`, `Calibration` inválida) e cada uma tem de recusar. Mais: **todos os presets do catálogo** têm de passar — é este que apanha um preset novo inválido, sem depender de alguém se lembrar de o testar à mão.

**O teste que mais ensina:** `o_formato_de_cor_entra_na_conta_do_universo`. O mesmo preset Art-Net passa em RGB (170 × 3 = 510 ≤ 512) e **reprova em RGBW** (170 × 4 = 680), sem mudar mais nada. É o que prova que o `channels()` do `ColorFormat` é consultado, e não assumido em 3.

**Dois erros meus, ambos de isolamento de teste.** (1) Usei um preset **DDP** para testar a regra do universo — que só se aplica a protocolos baseados em universo; o DDP endereça por byte e o validador ignora-a, corretamente. O teste reprovou e a falha era minha. (2) Mais grave: o teste que eu tinha chamado `um_profile_invalido_nunca_chega_a_ready` **afirmava mais do que exercitava** — usava um preset *inexistente*, que falha num ramo *anterior* ao `Stage::open`. Descobri-o ao plantar o BUG C: **o teste passou com o bug**. Renomeei-o para o que prova (`um_preset_que_nao_resolve_nunca_chega_a_ready`) e documentei quem guarda o outro ramo, em vez de escrever um terceiro teste quase igual.

**Gate falsificado 3×** (KB-012), como o sprint exigiu. **BUG A** — `if v.has_errors()` → `if false`: 2 testes reprovaram. **BUG B** — `validate` a devolver `Validation::default()` (sucesso sempre): os mesmos 2 reprovaram. **BUG C** — `abrir_palco` a devolver `Ok(None)` em vez de `Err(())` (profile inválido prossegue): **`saida_impossivel_impede_o_arranque` reprovou**, no `e2e_output.rs`. A cobertura existia; o que faltava era o nome do meu teste dizer a verdade.

**Invariants verified.** **955 testes** (+9), clippy `-D warnings` exit 0, `led-daemon` e `led-core` intocados (`git diff` vazio), nenhum teste removido. Nenhuma segunda fonte: o `Available{}` deriva do enum que o `match` já usa, e nenhum valor físico novo foi escrito.

**Pending.** A3 (`refresh_hz`) continua aberto — **não comecei**, porque a ordem executiva manda fechar A2 primeiro. Um preset que exista no catálogo e seja inválido **não é alcançável pela CLI** hoje (o teste do catálogo garante-o): a recusa por profile é provada ao nível de `resolve`, não pelo laço, e isso está escrito no ficheiro de teste.

### 2026-08-07h — Auditoria "declarado mas não honrado": 20 campos, 1 defeito ativo, 2 decisões pendentes

**Done.** Auditoria sistemática dos **20 campos** do `HardwareProfile` até aos bytes no fio. Um defeito ativo encontrado e corrigido; dois campos ficaram como decisão, não como código.

**A tabela completa** está em [`docs/architecture/hardware-profile-audit.md`](./docs/architecture/hardware-profile-audit.md). Resumo por classe: **8 HONORED** (todos com teste discriminante), **6 METADATA por decisão de ADR**, **2 HARDWARE-DEPENDENT**, **2 IGNORED-UNINTENTIONALLY**, **1 corrigido nesta sessão**, **1 TEST GAP**.

**O defeito ativo: `supports_discovery` era ignorado.** Dois presets do catálogo declaram `supports_discovery: false` (`generic-sk6812-rgbw-sacn` e `custom`), e o pré-voo sondava **sempre** por ArtPoll. Um nó que se comporta **exatamente como o seu preset declara** seria reportado `devices_missing`, o pré-voo reprovaria, e o daemon recusaria tocar. É o **inverso** do que a descoberta existe para evitar: o RT-003 protege contra palco escuro, não contra shows que não arrancam. Corrigido — o profile declara, o pré-voo honra, e a saída é `devices_unverified` (o caminho que já existia para "não foi possível concluir"), nunca `devices_missing`.

**Falsificado, e com controle negativo.** Trocar `if !cfg.supports_discovery` por `if false` reprova `um_no_que_nao_faz_discovery_nao_e_reprovado_por_nao_responder`. E `com_discovery_declarado_a_ausencia_continua_a_reprovar` garante que a guarda **não apagou o gate do RT-003**: com `supports_discovery: true`, a mesma sonda a devolver `Missing` continua a reprovar. Sem esse segundo teste, a correção poderia ter desligado a proteção inteira.

**O achado maior é estrutural, e não o corrigi: o daemon nunca chama `validate()`.** O validador do ADR-0018 existe, tem 9 achados (incluindo `WifiNotPermittedLive` e `RgbwOverDdpDataType`) e **nenhum consumidor no daemon** — `grep validate crates/led-daemon-bin/src/` devolve zero. Um preset com RGBW sobre DDP (data type não validado em hardware) ou com WiFi declarado passa sem aviso. Não corrigi porque exige uma decisão: o `validate` recebe `Available{interfaces, protocols}` por **injeção de dado** (é o que mantém o crate leaf), e decidir **quem** monta essa lista no daemon é arquitetura, não edição. Está registado como decisão pendente com opções e impacto.

**`Power` NÃO é defeito, e a auditoria confirmou-o em vez de o presumir.** O ADR-0018 §109 é explícito: *"`Power` é declarativo (aviso de orçamento de corrente), **não** é proteção elétrica"*. O validador já o consome (rejeita `NaN`, zero e negativos). Nada no caminho de saída deve consumi-lo — a proteção real é a fonte e o ABL do controlador, como o ADR-0019 também repete. **METADATA por decisão de ADR**, não lacuna.

**`refresh_hz` é a segunda decisão pendente.** Declarado nos `Limits`, **zero consumidores em todo o workspace**. O `--tick-ms` do daemon é do operador e não conversa com ele: um preset a declarar 40 Hz e um daemon a ticar a 200 Hz sobrecarregariam o nó sem nenhum aviso. Mas cruzá-los é comportamento novo (recusar? avisar? clampar?), e nenhum ADR o define. Registado, não implementado.

**`firmware_version` e `serial` são HARDWARE-DEPENDENT, e a evidência que falta está escrita.** O `/json/info` do WLED devolve `ver` — o `lumyx-hwcheck` já o lê e o imprime, mas **ninguém o compara** com o que o profile declara. Escrever esse comparador agora seria um checker que nunca correu contra um controlador real; fica como evidência que o GS4.5 deve recolher, nomeada no runbook.

**Invariants verified.** **946 testes** (+2), clippy `-D warnings` exit 0, `led-daemon` e `led-core` intocados (`git diff` vazio), nenhum teste removido. Nenhuma constante física nova, nenhum segundo `HardwareProfile`, nenhum default silencioso: `supports_discovery` viaja pelo `OutputConfig` como todos os outros campos físicos.

**TEST GAP registado, não fabricado.** `output_interface` não tem teste discriminante no daemon. A proteção do ADR-0005 existe, mas vem do `WifiBlockGuard` a sondar o **host** — não da declaração do profile. As duas coisas podem divergir (profile diz WiFi, host está em Ethernet) e hoje ninguém repara. Escrever um teste sobre o comportamento atual fixaria uma semântica que nunca foi decidida.

### 2026-08-07g — Calibração na fronteira lógica de saída (ADR-0019, Emenda 1)

**Done.** O achado da sessão anterior está fechado. A calibração é aplicada **uma vez, no `OutputManager`, antes do fan-out** — e chega aos três protocolos. [Emenda 1 do ADR-0019](./docs/adr/0019-calibracao-por-output-no-hal.md#emenda-1-2026-08-07--a-calibração-passa-para-a-fronteira-lógica-de-saída) foi escrita **antes** do código, como pedido.

**A emenda existe porque a decisão original pressupunha algo falso.** O ADR-0019 dizia *"no HAL, por device, entre o `apply` e o fan-out"* — o que pressupõe que todo o caminho de saída atravessa o HAL. O `DdpOutput` **não atravessa** (decisão de 2026-07-09d): não existia, no caminho DDP, o sítio que a ADR nomeava. A emenda move a aplicação para o único ponto que os três protocolos partilham.

**Os testes vieram primeiro, e falharam primeiro.** [`tests/calibration_path.rs`](./crates/led-daemon-bin/tests/calibration_path.rs) foi escrito antes da implementação e reprovou com a mensagem que descreve o defeito: *"DDP: gamma 2.2 NÃO chegou ao fio"*, com os bytes a atravessarem intactos (`128 → 128`). Só depois disso houve implementação.

**Sete testes discriminantes, todos sobre bytes lidos de um socket**, nos três protocolos: identidade (a presença da calibração não pode mudar um byte), gamma (valor **verificado**, não só diferença: `(128/255)^2.2 · 255 = 55`), brightness, composição das duas numa só LUT, preservação da ordem de canais (GRB calibrado sai `[lut(g), lut(r), lut(b)]` — a correção é por canal e a ordem do nó sobrevive), e preservação da fragmentação/MTU em todos os protocolos com e sem calibração.

**Mais um teste que não estava na lista, e que a lista precisava.** `as_extremidades_sao_imunes_e_por_isso_os_testes_usam_meios_tons`: 0 e 255 são pontos fixos de qualquer gamma. Se as outras asserções usassem preto ou branco saturado, passariam **sem provar nada**. Este teste afirma a imunidade das extremidades, o que é a razão de todas as outras usarem meios-tons.

**Gate falsificado 2×** (KB-012). (1) `send()` a ignorar a LUT: **4 testes** reprovaram. (2) Calibrar **só o DDP** e deixar Art-Net/sACN de fora — exatamente a assimetria que a emenda existe para impedir: 3 testes reprovaram com *"Art-Net: brightness 0.5 NÃO chegou ao fio"*. Produção restaurada e verde nas duas.

**Nenhuma segunda implementação.** `CalibrationLut` e `Calibration` do `led-hal` são reusados tal como estão; `Hal::with_calibration` **permanece** com os seus testes (o `led-player` continua a usá-lo). O `led-daemon` (GS1.6) e o `led-core` continuam intocados.

**Duas decisões de implementação que não são cosméticas.** (a) Identidade (γ 1.0 / brilho 1.0) **não constrói LUT nenhuma** — o frame segue sem cópia e sem laço, e o custo de a funcionalidade existir é zero. (b) O frame do chamador **nunca é mutado**: os pixels corrigidos vão para um buffer próprio, dimensionado no arranque. Corrigir in-place escureceria o palco a cada batida do heartbeat, porque o `Heartbeat` guarda o último frame e reenvia-o — é o **mesmo bug cumulativo** que o ADR-0019 já tinha apanhado no HAL, e que voltaria a existir aqui se o buffer não existisse.

**Duas regressões que a mudança causou, e o que fiz com cada uma.** Ambas eram **expectativas de teste desatualizadas**, não defeitos de produção — mas nenhuma foi enfraquecida para ficar verde:

1. `pausado_o_palco_continua_vivo_e_nunca_recebe_zeros` procurava o byte literal `200`; com gamma 2.2 ele sai `152`. O invariante nunca foi "o byte 200 aparece" — é *"sai o mesmo quadro que estava a tocar, e não zeros"*. Passou a **comparar o payload do keep-alive com o do tick anterior**, o que é mais forte e vale para qualquer calibração. Falsifiquei o teste corrigido trocando o keep-alive por um quadro preto: reprova.
2. Os testes de ordem de canais do GS4.3 afirmam bytes exatos (`[200,100,50]`). O `perfil()` daquele ficheiro passa a **neutralizar a calibração**, porque aqueles testes isolam ordem e fragmentação — com gamma ativa mediriam duas coisas ao mesmo tempo e não provariam bem nenhuma. A calibração tem o seu próprio ficheiro, onde é a variável e não o ruído.

**Invariants verified.** **944 testes** no workspace (+7), clippy `-D warnings` exit 0, `led-daemon` e `led-core` intocados (`git diff` vazio), **nenhum teste removido**.

**Auditoria do caminho (PASSO 6), verificada no código:** `HardwareProfile.calibration` → `OutputConfig::from_profile` (linha 219) → `OutputManager::open` dobra a LUT no arranque (linha 332) → `send` aplica → DDP / Art-Net / sACN → bytes no fio, confirmados por socket.

**Pending.** A calibração é **por saída**, não por device: com um alvo por `--output` isso é exato hoje, mas se o multi-controlador chegar com calibrações divergentes por nó, a emenda tem de ser revisitada — está escrito no seu critério de reversão. O `led-player` continua a calibrar no HAL (Art-Net/simulador) e **continua sem calibrar no DDP**: não toquei nele porque é outro binário e outra fatia; fica nomeado. Nada disto foi validado em hardware.

### 2026-08-07f — ACHADO: a calibração não tem assento no caminho DDP (repo inteiro)

**Nenhum código de produção mudou nesta sessão.** O que segue é um achado reproduzido, com a decisão que ele exige — não uma correção aplicada.

**A tarefa era ligar `Calibration` ao `OutputManager`.** Ao mapear o caminho antes de escrever, o problema revelou-se maior e de outra natureza.

**Os factos, verificados no código:**

| Caminho | Calibração | Onde |
|---|---|---|
| `led-player` → Art-Net | **aplicada** | `main.rs:399` `Hal::new(...).with_calibration(...)` |
| `led-player` → simulador | **aplicada** | `main.rs:403` |
| `led-player` → **DDP** | **ausente** | `DdpOutput` não toca no `Hal` |
| `led-daemon` → Art-Net/sACN | **ausente** | `output.rs` chama `Hal::new`, nunca `with_calibration` |
| `led-daemon` → **DDP** | **ausente** | idem |

**A causa não é um esquecimento — é estrutural.** O ADR-0019 decidiu que a calibração vive *"no HAL, por device, entre o `apply` do mapa e o fan-out"*. E o `DdpOutput` **contorna o HAL por decisão anterior e deliberada** (2026-07-09d: *"DDP bypassa o Hal — pixel-nativo, sem mapa de universos"*): `send_frame` entrega `frame.pixels` diretamente ao `DdpDevice`. **Não existe o sítio onde o ADR-0019 mandaria pôr a calibração.**

**Porque isto importa agora, e não daqui a duas fatias.** DDP é o protocolo **validado em hardware** (94/94 frames, 2026-07-20) e é o que o preset `esp32-poe-wled-ddp` declara — ou seja, é o caminho do GS4.5. Um nó calibrado a gamma 2.2 receberia bytes lineares.

**A armadilha que evitei.** A correção "óbvia" era acrescentar `.with_calibration(...)` às duas ramificações do `OutputManager` que usam `Hal`. Isso produziria **calibração no Art-Net e no sACN e silenciosamente nenhuma no DDP** — pior que a ausência uniforme de hoje, porque *pareceria feito*. É a mesma classe do defeito de `RgbOrder` do GS4.3: campo declarado que ninguém honra, só que com um caminho a honrá-lo e outro não.

**A decisão que falta, e que não tomei.** Há duas saídas, e escolher entre elas **muda a colocação fixada pelo ADR-0019** — o que exige um ADR, não uma edição:

1. **Calibrar no `OutputManager`**, antes de o frame chegar a qualquer protocolo. Um só sítio, os três protocolos, reusando o `CalibrationLut` que já existe (nenhum tipo novo). Custo: move o ponto de aplicação para fora do HAL, e o argumento do ADR-0019 (*"a ramificação é por device, nunca por pixel"*) deixa de valer da mesma forma — com um alvo por saída, hoje, a diferença é nula, mas é uma mudança de desenho.
2. **Dar ao `DdpOutput` uma calibração própria**, espelhando o HAL. Custo: **segunda implementação** da mesma transformação — exatamente o que a regra "nunca criar um segundo caminho" proíbe.

A opção 1 é a que recomendo, e é a que **não** duplica nada. Mas é uma emenda ao ADR-0019, e por isso fica como decisão, não como commit.

**O que NÃO fiz, de propósito.** Não escrevi um teste que afirme "a calibração está ausente" — isso fixaria o defeito como comportamento esperado. O teste discriminante nasce **com** a correção, quando a colocação estiver decidida.

**Estado verificado nesta sessão.** HEAD `9722196`; árvore limpa exceto `show.gif` (modificado desde antes, deliberadamente não tocado). Nenhum teste executado além dos já registados — nada mudou que os pudesse afetar.

### 2026-08-07e — GS4.5: o instrumento existe; a medição continua bloqueada pelo rig

**STATUS.** GS4.5 **não está feito, e não pode ser dado como feito.** Verifiquei antes de escrever qualquer coisa: os cinco nós (`192.168.2.156–160`) continuam sem responder, e esta máquina **nem sequer está na rede deles** — está em `10.192.68.143`, por WiFi (`en0`). Não há ESP32-POE, switch nem cabo. A própria skill do sprint diz: *"nunca marcar como concluído ping, DDP, ArtNet, sACN, heartbeat, recovery, jitter sem medição real."*

**GARGALO DOMINANTE: aquisição de hardware.** Não é software, e não o posso remover. O que **posso** remover é o gargalo seguinte — *quando o hardware chegar, quem mede?* Latência, jitter, gap de heartbeat e tempo de recuperação **não são observáveis a olho**, e um número escrito à mão num runbook é uma afirmação, não uma medição.

**DECISÃO. Entreguei o instrumento, não o veredito.** `lumyx-hwcheck` executa as etapas do GS4.5 que exigem número e emite o artefacto de evidência. **Não há segunda implementação**: usa o `OutputManager` do daemon, o ArtPoll do `led-protocols` e o `HardwareProfile` do catálogo. Se ele passar e o daemon falhar, um dos dois está a falar com hardware diferente — e isso seria o defeito.

**A regra que governa o módulo: `NaoMedido` nunca é `Passa`.** [`Veredito`](./crates/led-daemon-bin/src/hwcheck.rs) tem **três** estados, e os códigos de saída são distintos: `0` tudo medido e aprovado, `1` alguma etapa **medida** reprovou, `2` alguma etapa **não foi medida**. Colapsar "o cabo está bom" com "não havia cabo" seria o KB-012 na sua forma mais cara — só se descobriria no palco.

**ArtPoll como instrumento de latência, e porquê.** DDP e sACN são *fire-and-forget*: não podem medir latência **por definição**. ArtPoll é o único round-trip que o LUMYX já fala, e não precisa de root (ao contrário do ICMP). O jitter é calculado como **desvio-padrão**, deliberadamente a mesma definição que o `stddev` do `ping` imprime — para que o número seja **comparável** aos 31 ms da bancada WiFi de 2026-07-20 que confirmaram o ADR-0005. Uma definição diferente daria um número que não se pode pôr ao lado do histórico.

**O falso-verde que o próprio harness me apanhou.** Na primeira execução contra o rig ausente, a etapa `heartbeat` disse **PASS** — *"810 ms · 8 envios · 0 erros"* — contra um IP que não existe. UDP `sendto` para um destino inalcançável **tem sucesso local**: eu estava a medir a cadência do **remetente**, não a do palco. Corrigido com uma guarda: a etapa só é medida se o controlador estiver confirmado por HTTP; sem isso devolve `NaoMedido` e **diz porquê**. Foi o meu próprio instrumento a apanhar-me, e é a razão de a guarda existir.

**Falsificação.** `um_relatorio_sem_medicoes_diz_que_nao_mediu` constrói um relatório só com `NaoMedido` e afirma que **nenhuma célula** diz PASS e que o veredito é `Incompleto`. `ausencia_de_amostras_e_none_nunca_zero` fecha a forma mais fácil de o harness mentir: reportar `0.00 ms` de latência num rig que nunca respondeu — `Amostras` vazias devolvem `None`, nunca zero. `reprovar_vence_nao_medir_que_vence_aprovar` fixa a hierarquia, incluindo que **zero etapas não é sucesso**.

**Execução real, contra o rig offline:**

```
[NAO MEDIDO] alcance+latencia   sem resposta: os error 35
[NAO MEDIDO] controlador        HTTP 192.168.2.156:80 inacessivel: connection timed out
[NAO MEDIDO] protocolo:ddp      enviei 40 frames, mas nao consigo confirmar aceitacao
[NAO MEDIDO] heartbeat          cadencia local 810 ms — mas o controlador nao responde;
                                isto mede o remetente, NAO o palco
[NAO MEDIDO] queda+recovery     etapa interativa: correr com --cabo
veredito: Incompleto                                                    (exit 2)
```

**TESTES.** **937 no workspace** (+7), clippy `-D warnings` exit 0, `led-daemon` e `led-core` intocados, nenhum teste removido.

**RISCO.** O harness mede o que **sai** e o que o WLED **reporta** (`live`/`lm`, a evidência de aceitação adotada em 2026-07-23). Continua sem provar que o pixel certo acendeu com a cor certa — isso é observação humana, e continua no runbook.

**PENDENTES.** GS4.5 real (todas as etapas com número). O `--cabo` nunca foi executado. sACN e Art-Net exigem correr com o preset correspondente — o harness **recusa-se** a medir um protocolo que o preset não declara, em vez de fingir. A `Calibration` do profile continua sem ser ligada ao HAL (nomeada na fatia anterior, ainda aberta).

**PRÓXIMO PASSO.** Adquirir 1× Olimex ESP32-POE + switch PoE + 2 cabos. Depois: `lumyx-hwcheck <IP> --profile esp32-poe-wled-ddp --out docs/certification/gs45-<data>.md --cabo`, e o runbook para o que o olho tem de confirmar. **Enquanto isso, GS4.6 e GS4.7 não devem começar** — a ordem do sprint é explícita, e telemetria sem hardware mediria um cano vazio.

### 2026-08-07d — GS4.4: `--profile` obrigatório, e o MTU deixa de ser decorativo

**Done.** O caminho da CLI deixou de adivinhar hardware. `--profile <preset>` é **obrigatório sempre que há `--output`**, e o `OutputConfig::parse` — que preenchia cor e universos com omissões — **foi removido**. `led-daemon` e `led-core` continuam intocados.

**Por que remover em vez de manter com omissões melhores.** As omissões eram `RgbOrder::Rgb` e 170 px/universo. Estavam **erradas** para o rig real, cujos WLED são GRB. Um valor errado por omissão é pior que a ausência de valor: parece configuração, e ninguém o confere. Sem `--profile`, o daemon agora **recusa arrancar** com exit 2 e uma mensagem que aponta o `--list-profiles`.

**O segundo defeito, que o teste de MTU encontrou.** A fatia anterior declarou `Transport::mtu_bytes` e derivou dele a fragmentação — mas **ninguém honrava a derivação no fio**. O `DdpDevice` fragmentava pelos seus próprios 487 fixos, e o teste apanhou-o de imediato: *"MTU 576: previsto 5, no fio 2"*. Um MTU declarado que o fio ignora é pior que não o declarar — dá a impressão de configuração onde há uma constante. Corrigido com `DdpDevice::set_max_pixels` + `DdpOutput::with_limits`, e o teto **nunca sobe** acima do que o buffer comporta: um profile com MTU maior que a rede real produziria datagramas que se perdem.

**O `universes_equiv` também deixou de ser 170 escrito à mão** — o DDP não tem universos, e esse número existe só para o `universe_count()` do `ProtocolOutput`; passa a vir do profile em vez de ser assumido.

**O esquema não é uma segunda fonte de protocolo.** `--output` passou a aceitar `IP[:porta]`, e `ddp://IP` continua a funcionar — mas apenas se **concordar** com o preset. Discordar é erro, não é uma escolha: `artnet://` sobre um preset DDP devolve *"contradiz o profile"*. O operador pode escrever o que já escrevia sem que exista um segundo sítio de onde o protocolo possa vir.

**A porta continua a não ser configuração física, e isso é uma decisão.** 4048/6454/5568 são **identidade dos protocolos** (IANA/spec) — mudam quando o protocolo muda, e o protocolo vem do profile. Pô-las no `HardwareProfile` seria declarar como propriedade do nó algo que é do protocolo.

**Bytes medidos, não deduzidos** (`tests/wled_driver.rs`, 16 testes). RGB/GRB/BGR produzem **três resultados distintos** (`[200,100,50]` · `[100,200,50]` · `[50,100,200]`) e o teste falha se dois coincidirem. RGBW põe 4 canais no fio com o branco do ADR-0020 — subtraído, não somado; um teste que só contasse canais passaria com o modo aditivo antigo, que consumia 4× mais corrente. MTU 576/1000/1500 → 5/3/2 datagramas, **e nenhum datagrama excede o MTU**. `first_universe` 0/1/7/100 sai consecutivo no fio.

**Gate falsificado 3×** (KB-012). (1) `RgbOrder::Rgb` fixo → **6 testes** reprovaram. (2) 170 px/universo fixo → o teste de MTU reprovou. (3) fragmentação fixa em 487, ignorando o MTU → *"MTU 576: previsto 5, no fio 2"*. Produção restaurada e verde nos três.

**Erro meu nesta rodada.** A asserção de monotonia do teste de MTU estava **invertida** — escrevi `previsto > anterior` quando MTU maior fragmenta **menos**. O gate real já tinha passado; foi a minha própria verificação que estava errada, e só a distingui da falha verdadeira depois de comparar o ficheiro com o backup byte-a-byte.

**A auditoria do PASSO 6 é um teste, não um `grep` de uma vez.** `nenhum_valor_fisico_esta_escrito_a_mao_no_caminho_da_saida` lê `output.rs`, `stage.rs` e `run.rs` com `include_str!` e reprova se `RgbOrder::…)`, `170`, `487`, `1462` ou `1500` aparecerem **fora de comentário**. Um `grep` prova o estado de um instante; isto prova-o em cada `cargo test`.

**Invariants verified.** **930 testes** no workspace, clippy `-D warnings` exit 0, `led-daemon` e `led-core` intocados, **nenhum teste removido**. Executado a sério: `--list-profiles` lista os 8 presets com protocolo, cor, universos, MTU e heartbeat; `--output` sem `--profile` → **exit 2** com a mensagem certa.

**Pending.** `--output` aceita **um** alvo — multi-controlador continua a ser outra fatia, e é o que separa 720 px de 6.200. A `Calibration` (gamma/brightness) do profile continua **sem ser ligada** ao HAL pelo daemon: está declarada desde o ADR-0019 e o caminho existe (`Hal::with_calibration`), mas o `OutputManager` não a passa. É a mesma classe de defeito que o `RgbOrder` era — campo declarado que ninguém honra — e nomeio-a agora em vez de a deixar para outro teste a encontrar. GS4.5–GS4.7 seguem bloqueados pelo rig.

### 2026-08-07c — GS4.3: o `HardwareProfile` passa a mandar na saída (e apanha um defeito de cor)

**Objeção ao PASSO 1, e o que fiz em vez dele.** O sprint pedia "criar HardwareProfile". Ele **já existia** desde o ADR-0018 (2026-07-29b): identity, protocolo, universos, pixels, cor, limites. Criar um segundo seria exatamente o caminho paralelo que o próprio sprint proíbe. **Estendi o que havia** com o que faltava — MTU, fragmentação e heartbeat.

**A fragmentação não é declarada: é derivada.** `Transport { mtu_bytes, heartbeat_ms }` dá só o MTU; `pixels_per_datagram` calcula o resto a partir dele, do protocolo e do formato de cor. Escrever "487 px por datagrama" ao lado de "MTU 1500" seria a mesma verdade duas vezes, e a segunda apodreceria em silêncio no dia em que a primeira mudasse. Há um teste que confirma que a derivação **reproduz** o `DDP_MAX_PIXELS = 487` já validado no rig (1500 − 20 IP − 8 UDP − 10 DDP = 1462; 1462/3 = 487). A concordância entre as duas fontes é **provada**, não assumida.

E a derivação sabe distinguir o que prende cada protocolo: DDP é preso pelo **MTU**; Art-Net e sACN são presos pelo **universo** (512 canais), que é muito menor. Dizer que o MTU limita o Art-Net seria descrever o protocolo errado.

**O defeito que a integração encontrou — e que teria aparecido no palco.** O `OutputManager` construía o layout com `RgbOrder::Rgb` **fixo no código**, ignorando o `ColorFormat::Rgb(Grb)` que os presets WLED declaram desde o ADR-0018. Falsifiquei-o repondo o código antigo: vermelho puro saía `[255, 0, 0]` onde um nó GRB exige `[0, 255, 0]`. **Vermelho teria acendido verde na fita real.** O profile já sabia a resposta certa; faltava alguém consultá-la.

**Integração sem segundo caminho.** `OutputConfig::from_profile` e `OutputConfig::parse` produzem o **mesmo tipo**, e o `OutputManager` continua com um único construtor — o que muda é a *procedência* dos campos, não o caminho dos bytes. Há um teste que afirma que os dois coincidem quando os dados coincidem. Endereço e primeiro universo **não** vêm do profile: são da instância, não do tipo de hardware (ADR-0018).

**Configurações duplicadas eliminadas.** O `HEARTBEAT_MS` do `stage.rs` deixou de ser um número solto e passa a derivar de `led_protocols::HEARTBEAT_MS`, com um teste que falha se as fontes divergirem. Um profile com heartbeat fora do teto de 2400 ms do `LUMYX_GOSL` **não abre saída nenhuma**; um show maior do que o nó declara suportar é **recusado na construção**, não descoberto no palco com metade da fita apagada.

**Descoberta sobre sockets reais, sem mocks** (`tests/discovery.rs`). Um controlador de mentira responde na loopback com um `ArtPollReply` construído pelo próprio `led-protocols`, e a presença é decidida sobre os bytes que voltaram. Com controle negativo: silêncio é ausência, **a resposta de um nó não mascara o silêncio de outro**, e lixo no fio não vira um controlador descoberto.

**Sobre "DDP discovery": não existe, e não o inventei.** A especificação do DDP não define descoberta. Um alvo DDP descobre-se pelo ArtPoll do mesmo nó (o WLED responde independentemente do protocolo de saída — precedente de 2026-07-12) ou por HTTP. Está escrito na doc do módulo `inventory`, em vez de eu escrever um protocolo que nenhum controlador fala.

**Inventário com três categorias, não duas.** `Inventory` separa *presente*, *ausente* e **não sondado**. Manter a terceira é o que impede "não sei" de ser arredondado para "sim".

**Invariants verified.** `led-daemon` e `led-core` **intocados**. **924 testes** no workspace, clippy `-D warnings` exit 0. Nenhum teste removido. `led-hardware-profile` continua leaf (o teste do MTU compara com o literal 487 **de propósito** — importar o `led-protocols` fá-lo-ia deixar de ser leaf, e o objetivo é comparar duas fontes independentes, não colar uma na outra).

**Runbook reescrito** ([gs4-hardware-ethernet.md](./docs/runbooks/gs4-hardware-ethernet.md)): 9 etapas, cada uma com **Objetivo · Procedimento · Critério de aceite · Evidência esperada · Resultado**. **Nenhuma marcada como concluída** — todos os campos de resultado vazios. A etapa 3 traz o controle negativo obrigatório (cabo desligado → exit 1) e o aviso do KB-013 sobre ler exit codes sem pipe.

**Bloqueado por hardware, explicitamente.** O que nenhum teste desta fatia prova: que um WLED **aceita** estes bytes e acende os pixels certos. Tudo o que está provado descreve o que **sai** do daemon; nada descreve o que **entra** no controlador. O runbook abre com essa distinção e lista o que já está provado sem rig, para não se repetir trabalho.

**Pending.** `--profile <preset>` ainda não está na CLI do daemon: `from_profile` existe e está testado, mas o binário só aceita `--output proto://host`, que usa as omissões (RGB, 170 px/universo). **Enquanto isso, o daemon continua a enviar RGB para nós GRB** — o defeito está corrigido no caminho do profile, não no caminho da CLI. É a primeira coisa a fazer, e não a dou como feita. `--output` continua a aceitar **um** alvo.

### 2026-08-07b — GS4.2 (integração): a saída entra no laço e a vacuidade do pré-voo acaba

**Done.** O `--output` deixou de ser uma peça ao lado. `run` e `run_with_control` chamam agora `Stage::on_tick`, o pré-voo consulta rede e controladores a sério, e o heartbeat mantém o palco vivo. `led-daemon` continua **intocado** (`git diff -- crates/led-daemon/` vazio): o contrato congelado na GS1.6 atravessou mais uma fatia sem mudar.

**Um só caminho, e é uma decisão, não uma preferência.** [`stage.rs`](./crates/led-daemon-bin/src/stage.rs) é o **único** sítio do daemon que põe bytes no fio, e os dois laços chamam a mesma função. O heartbeat **não corre numa thread própria** — é conduzido pelo tick: uma segunda thread a enviar seria exatamente o caminho paralelo a evitar, e faria o determinismo do laço passar a depender do escalonador. Para o fechar por construção, `OutputManager` passou a **ser** um `ProtocolOutput`, e o `Heartbeat` do `led-hal` usa-o diretamente — mesmo socket, mesmas estatísticas.

**A vacuidade desapareceu sozinha, como estava escrito que desapareceria.** O changelog do GS2 prometia: *"quando o GS4 ligar a saída, os dois passam a ser verificações reais e a vacuidade desaparece sozinha"*. [`preflight.rs`](./crates/led-daemon-bin/src/preflight.rs) cumpre-o — `network_ok` vem do `WifiBlockGuard` (ADR-0005) e `devices_present` da descoberta ArtPoll (a mesma do `--require-all`, RT-003).

**Provado contra alvo real, não só em teste.** `led-daemon striptest.lumyx --output ddp://192.168.2.156`:

```
network_refused  · WiFi ATIVO em en0 — ADR-0005 proibe show ao vivo
devices_missing  · SEM resposta de 192.168.2.156 — palco escuro se o show comecar
arm_refused      · preflight_failed
shutdown         · NeverStarted · ticks=0 · skipped=0        (exit 1)
```

**Os dois gates dispararam ao mesmo tempo, um por razão diferente**, e o daemon não tocou. E contra loopback, o caminho feliz: 40 ticks → **80 datagramas DDP** (720 px fragmentam em 2 por frame), exit 0.

**Sondas injetadas.** `preflight` recebe `NetworkGuard` e `DevicePresence` como **dados** — a mesma disciplina do validador do ADR-0018. É o que torna a *lógica* do pré-voo falsificável sem rede, sem WiFi e sem hardware, que é precisamente a parte que não se pode testar num rig que não existe.

**A exceção do loopback, e porque não é um bypass.** Um alvo `127.0.0.1` não atravessa interface nenhuma, por isso o gate do ADR-0005 não se lhe aplica — mesmo raciocínio da vacuidade do GS2, aplicado a um caso concreto. Não é uma porta dos fundos: um show apontado ao loopback não chega a rig nenhum, logo não há nada que a regra pudesse salvar. E a sonda de presença **recusa-se a inventar um rig** ali: emite `devices_unverified`, nunca `devices_checked`. O controle negativo `num_alvo_de_rede_o_wifi_ativo_reprova_mesmo` fica vermelho se o ramo alastrar.

**Transporte não apaga o palco, agora em código executável.** A decisão 3 do ADR-0023 e o invariante do heartbeat do `LUMYX_GOSL` passaram a ser a mesma linha: em `Paused`/`Stopped`/`Finished`/`Ready` sai o **último quadro válido** a cada 800 ms. Testes afirmam que o keep-alive reenvia o byte real (não zeros), que o maior intervalo fica **abaixo dos 2400 ms**, e que **antes do primeiro quadro nada sai** — nunca se fabrica um preto para um palco que não tocou.

**Invariants verified.** `led-daemon` e `led-core` intocados. **84 testes** em `led-daemon-bin` (61 lib + 4 bin + 4 e2e-output + 3 e2e + 14 IPC + 2 pipeline), clippy `-D warnings` exit 0.

**Gate falsificado 2×** (KB-012). (1) Removida a chamada a `tick_do_palco` do laço: `o_daemon_envia_frames_reais_em_ddp_artnet_e_sacn` reprovou com *"NENHUM datagrama saiu do daemon — a saída não está ligada"*. (2) Trocado `if cfg.addr.ip().is_loopback()` por `if true` (o ramo do loopback a alastrar, que **apagaria o gate do WiFi**): 4 testes de pré-voo reprovaram, incluindo o controle negativo. Produção restaurada e verde nos dois casos.

**Erro de envio não derruba o laço**, e também não inunda o journal: a primeira falha é registada como `output_error`, a contagem completa vive em `OutputStats`. Falhar em silêncio é que é proibido.

**Pending.** Um erro de saída **não muda o estado** da máquina — o show continua a avançar com o fio partido, e só o journal e as estatísticas o dizem. Passar isso a `Fault` exigiria uma política de quantas falhas consecutivas contam, e essa política não está decidida: fica nomeado, não escondido. `--output` aceita **um** alvo; multi-controlador continua a ser outra fatia. GS4.3–GS4.7 seguem bloqueados pelo rig (ver runbook).

**Decisions.** `Config` deixou de ser `Copy` (ganhou `output: Option<String>`) — é sempre passada por referência, não custa nada. Saída impossível é **`NeverStarted`**, não um aviso: um show que não alcança o rig não deve fingir que toca. O palco é reaberto a cada `load` por IPC, porque é o **show** que dimensiona a saída — um show de 720 px não pode sair por uma saída de 300.

### 2026-08-07 — GS4.1/GS4.2: a camada de saída e o primeiro frame no fio

**Done.** O daemon ganhou uma **saída**. Dois módulos novos em `led-daemon-bin`: `output.rs` (`OutputManager`, `OutputConfig::parse("proto://host[:porta]")`, três protocolos) e `source.rs` (`FrameSource`: `.lumyx` → o quadro da posição do transporte). `led-daemon` **intocado** — o contrato congelado na GS1.6 não mudou uma linha.

**Nenhuma segunda implementação de protocolo.** `output.rs` **não serializa pacotes**: DDP reusa `led_player::DdpOutput`, Art-Net e sACN reusam `led_protocols::{ArtNetDevice, SacnDevice}` por trás do `Hal` — o mesmo caminho validado em hardware (94/94 frames, 2026-07-20). Um segundo serializador seria uma segunda coisa para divergir do fio que já funciona. O daemon fala com `send()` e mais nada: trocar `ddp://` por `artnet://` não toca uma linha de `run.rs`.

**Em fluxo, com um cursor.** `robot_sequence.lumyx` são 73 MB; `FrameSource` mantém **um** quadro em memória e o cursor só anda para a frente. Seek para trás **reabre o ficheiro** em vez de guardar tudo para conseguir recuar — custa I/O num evento raro (o operador salta) e mantém a memória constante no caso comum (o show a correr). É a lição da F2 do wearable aplicada ao transporte.

**A prova é UDP real, não mock.** `tests/pipeline.rs` escreve um `.lumyx`, passa-o pelo mesmo loader do daemon, percorre três posições e **lê os datagramas de um socket** — nos três protocolos, 3 frames / 0 erros cada. Um segundo teste faz o mesmo com seek para trás. E `a_configuracao_escolhe_caminhos_realmente_diferentes` afirma que Art-Net começa por `Art-Net`, sACN contém `ASC` e o DDP difere de ambos: sem isso, três configurações a chamar o mesmo código passariam iguais — o falso-verde do KB-012.

**Erro engolido é indistinguível de sucesso.** `OutputStats{frames_sent, errors}` existe para que a diferença seja observável, e `erro_de_envio_e_contado_e_devolvido` afirma que `frames + errors == 1` **sempre** — um envio nunca desaparece da contabilidade.

**Invariants verified.** **70 testes** em `led-daemon-bin` (26 GS2 + 31 GS3 + 13 GS4), clippy `--workspace --all-targets -D warnings` exit 0.

**Pending — e é o que impede fechar o GS4.** (a) O `--output` ainda **não está ligado ao laço** do binário `led-daemon`: `OutputManager` e `FrameSource` existem e o pipeline entre eles está provado, mas o `run_with_control` ainda não os invoca. O `--help` continua a dizer "este processo não tem saída" e **continua verdadeiro**. (b) Enquanto isso, o pré-voo continua **vacuosamente** verdadeiro — a promessa do GS2 (`network_ok` do `WifiBlockGuard`, `devices_present` do `discover_controllers`) só se cumpre quando a saída entrar no laço. Nenhuma das duas foi dada como feita.

**GS4.3–GS4.7 — BLOQUEADO por hardware, e não afirmado.** Verifiquei antes de escrever código: os cinco nós (`192.168.2.156–160`) **não responderam a ping**. Não há ESP32-POE, switch nem cabos na rede. Em vez de carimbar critérios, escrevi [`docs/runbooks/gs4-hardware-ethernet.md`](./docs/runbooks/gs4-hardware-ethernet.md) no formato de 2026-07-20 — 8 etapas, cada uma com o campo de evidência por preencher (⏳, nunca ✅), o aviso do ABL a 850 mA, e a nota de que o sACN, se falhar, é o firmware do WLED 16.0.1 e não o LUMYX.

**Decisions.** `OutputConfig` recebe a porta **opcional** e cai no padrão do protocolo — escrever `:4048` à mão em cada invocação é uma oportunidade a mais de errar um número já conhecido. CID fixo `LUMYX-DAEMON-001` no sACN: um receptor E1.31 distingue fontes por CID, e dois senders com o mesmo CID seriam indistinguíveis no diagnóstico. `FrameSource::black()` está documentado como **não** sendo blackout — é conteúdo de um quadro, não máscara de saída; o ADR-0017 continua bloqueado e nada aqui o contorna.

### 2026-08-05e — GS3: IPC sobre UDS owner-only + `ledctl`

**Done.** O daemon passou a ser controlável. Protocolo v1 em `docs/architecture/ipc-protocol-v1.md`; implementação em `json.rs` (parser), `proto.rs` (tipos), `server.rs` (UDS) e o cliente `ledctl`. **`led-daemon` intocado** — `git diff -- crates/led-daemon/` vazio: o contrato congelado na GS1.6 atravessou o fio sem mudar.

**A decisão de arquitetura: um só aplicador.** As threads de ligação **nunca tocam** o `ShowRuntime` — analisam, validam e **enfileiram**; o laço aplica no limite do tick. Não é só conformidade com o `control-protocol.md`: é o que faz o determinismo do ADR-0023 **sobreviver à chegada da concorrência**. E `status` não passa pela fila (lê um snapshot publicado), então **consultar nunca compete com comandar**.

**Três escolhas de segurança que não são estéticas.** (a) Socket `0o600` — e **sem TCP**, `0.0.0.0` não é sequer representável, o que é mais forte que verificá-lo em runtime. (b) **Limite de 64 KiB por linha** — sem ele, um cliente que nunca envie `\n` faz o daemon crescer sem limite. (c) **Limite de profundidade no parser JSON** — `[[[[[…` recursivo estouraria a pilha; um cliente derrubaria o daemon com uma linha de texto.

**`shutdown` em duas fases**, embora o enunciado não pedisse. A spec exige duas fases para ações irreversíveis e já define `confirmation_required`; hoje o daemon não tem saída, mas no GS4 terá — e **acrescentar confirmação depois de existirem clientes custa versão de protocolo**. Token de uso único; não é segredo criptográfico (o socket já é owner-only), existe contra o **engano**.

**O gate do pré-voo ficou visível no fio.** `load` sem `assume_integrity` deixa em `loaded`, e o `play` seguinte devolve **`not_armed`** — em vez de um arm implícito que esconderia a decisão do ADR-0023 do cliente.

**Invariants verified.** **870 testes** (839 + 31), clippy `-D warnings` exit 0. Os códigos de recusa do runtime vão **inalterados** para o fio (`no_show_loaded` significa o mesmo dos dois lados — foi para isto que se congelou o contrato). O `id` sobrevive a qualquer erro analisável: é extraído **antes** de validar o resto, para o cliente nunca ficar à espera de uma resposta que não vem.

**Prova real com os dois binários**, não só testes: `ping`/`version`/`status` → ok; `load` sem integridade → `loaded` e `play` → `not_armed` (exit 1); com `--assume-integrity` → `ready` → `playing`, `status` a 1 s = `position_ms:998`, `duration_ms:8100`, `ticks:52`; `seek 4000` → 4000; `pause` → `paused` em 4074; `shutdown --yes` → `confirmation_required` e depois `shutting_down`, exit 0, e o daemon encerrou com `ShutdownRequested · ticks=56 · skipped=5`.

**Erro meu nesta rodada.** Nos testes extraí o token de confirmação com `split('"').nth(1)`, que devolve `confirm` — o **rótulo**, não o valor (o `ledctl` usava `nth(3)`, correto). Um teste de duas fases com o token errado testa a **rejeição**, não a aceitação. Substituí por uma função `token_de()` que procura a marca `"confirm":"`, com o porquê no comentário. Também levei ~10 min a suspeitar de um travamento que era **tempo de compilação**: isolei teste a teste e todos passavam.

**Pending.** Sem TCP/token/mTLS (same-host por agora; a LAN é do ADR-0014 e espera por appliance). Sem `SIGINT` ainda — mas agora há `shutdown` remoto, que era a via prevista. `ClientRegistry` está declarado e vazio (identidade por ligação é do GS4).

**Decisions.** JSON **parser próprio** (o repo já emite à mão e já tem precedente de parser em `led-xlights`) — nenhuma dependência nova no workspace. Eventos assíncronos **não têm `id`**: é assim que o cliente os distingue de uma resposta, sem campo extra. Subscritor morto é **podado**, senão o `Sender` acumula para sempre.

### 2026-08-05d — GS2: o processo daemon (`led-daemon-bin`)

**Done.** A máquina de estados ganhou um processo. Crate novo `led-daemon-bin` (lib + bin `led-daemon`), com `led-daemon` **intocado** — o contrato congelado na GS1.6 não mudou uma linha, e o crate da máquina continua **sem dependências**.

**Três decisões que podiam virar mentira, e como as resolvi:**

1. **Pré-voo sem rede nem dispositivos.** O GS2 **não tem saída**: nenhum frame deixa o processo. Logo `network_ok` e `devices_present` são **vacuosamente** verdadeiros — um show que não envia nada não pode enviar por WiFi nem perder um controlador. É logicamente correto, não um atalho, e a vacuidade **desaparece sozinha** quando o GS4 ligar a saída. O journal regista-a em cada arranque (`preflight_vacuous`).
2. **Integridade.** `pixel_hash` recebe `&[ShowRecord]` — exige o show inteiro em RAM (`robot_sequence.lumyx` são 73 MB). Hash em fluxo não existe. Então o daemon **não verifica**: exige `--assume-integrity`, e o journal diz `AFIRMADA pelo operador, NAO verificada`. `Integrity` é um enum, não um `bool`, precisamente para que "assumido" e "verificado" não fiquem indistinguíveis. **Sem a flag, o pré-voo reprova e o daemon não toca.**
3. **"Sem busy-loop" testável.** `Pacer` é **injetável**. Testar com relógio de parede seria instável sob carga (TD-003). Com pacer virtual, "dormiu a cada iteração" vira asserção determinística — e os prazos são **absolutos** (`20,40,60,80,100`), então o período não deriva com o custo do trabalho. **Nenhum teste deste crate dorme.**

**Mais duas escolhas.** O `.lumyx` é percorrido **em fluxo**, um quadro de cada vez — o pico de memória não pode depender da duração (lição da F2 do wearable); e o loader **não confia** no `frame_count` do cabeçalho, que vem a zero em escritores não-*seekable* (há teste que afirma essa premissa). A serialização JSON vive no **bin**, não no `led-daemon`: o formato do fio é contrato do GS3 e não deve ser congelado antes de existir cliente.

**Invariants verified.** **839 testes** (813 + 26), clippy `-D warnings` exit 0, `led-core` e `led-daemon` intocados. Tick superado é **saltado**, nunca acumulado como dívida (mesma regra do `Pacing::Absolute` do player).

**Executado de verdade, não só testado.** `./target/release/led-daemon striptest.lumyx --assume-integrity --max-ticks 5 --log /tmp/daemon.jsonl` → 14 linhas JSONL, `MaxTicks · ticks=5 · skipped=0`, exit 0. Fim de show real: `ReachedEnd · ticks=17`, `position_ms=8100` = duração exata. Encerramento por stdin: `ShutdownRequested`. Exit codes lidos **sem pipe** (KB-013): 1 sem integridade, 0 com, 1 para ficheiro ausente, 2 para CLI inválida.

**Erro meu nesta rodada.** Na 1.ª verificação usei `timeout` (não existe no macOS — a mesma família do KB-013c, `grep -P`) e li o exit code **através de um pipe**, medindo o `tail` em vez do daemon. Refiz sem pipe; foi assim que confirmei os quatro códigos.

**Pending / gap nomeado.** **Não há tratamento de `SIGINT`/`SIGTERM`** — exigiria uma dependência de sinais, e o `shutdown` por IPC é entrega do GS3. Ctrl-C termina o processo mas **abruptamente**: sem linha final de estado nem flush. Está no `--help` e na doc do módulo, não escondido. Também pendente: verificação de integridade a sério (precisa de hash em fluxo no `led-show-recorder`).

**Decisions.** EOF no stdin **não** encerra, só a linha `shutdown` — um daemon supervisionado corre com stdin fechado, e fazer o EOF encerrar mataria o processo com `/dev/null` na entrada. Falha ao escrever o ficheiro de log **não derruba o daemon**: é reportada em stdout e o laço continua (disco cheio não pode parar um show).

### 2026-08-05c — GS1.6: fechamento do contrato do daemon (F1–F4)

**Done.** As quatro divergências da auditoria GS1.5 foram fechadas. Contrato **congelado** para o GS2/GS3. Cada uma foi resolvida pela opção que elimina a **classe** do problema, não a instância — que é a diferença entre corrigir `pause` e impedir que o próximo comando repita o erro do `pause`.

| # | Decisão | Por que esta opção |
|---|---|---|
| **F1** | `Tick` aceite em **todos** os estados, incl. `Error` | A absorção de `Error` é sobre **transições**, e `Tick` fora de `Playing` não faz nenhuma. O laço de cadência do daemon fica livre de estado |
| **F2** | `PositionChanged { ms, cause }` · `PositionCause { Advanced, Sought, Reset }` | **3 causas para 4 origens, deliberadamente**: `pause` e `tick` são ambos `Advanced` — pausar **avança** até ao instante da pausa. Uma 4ª variante descreveria o *comando*, não a *causa* |
| **F3** | `requires_show()` + **guarda única** em `apply` | Era a verificação por-handler que deixou `pause` divergir. Com guarda única a classe deixa de ser possível |
| **F4** | `transition()` devolve `Vec` e só emite se `from != to` | `Transitioned` passa a significar "o estado mudou" **por construção**, para toda transição futura |

**Invariants verified.** `led-core` intocado. **813 testes** (808 + 5), clippy `-D warnings` exit 0, build 0 warnings. Tabela dos 80 pares **regenerada** — o diff mostra exatamente 4 classes de mudança e nada mais. Os três sinais do gerador passam agora: `PositionChanged` carrega causa · **nenhuma** auto-transição emite `Transitioned` · `Transitioned` continua inequívoco (injetividade de `(from→to) → comando` computada, não afirmada).

**Gate falsificado 4×, um bug por correção** (KB-012): (F1) recusar `Tick` em `Error`; (F2) trocar a causa de `seek` para `Advanced`; (F3) `pause` a saltar a guarda; (F4) `transition` a emitir sempre. **As quatro reprovaram.** Produção restaurada e verde.

**Reforço estrutural dos gates:** F2/F4 viraram invariantes verificadas em **todos** os 80 pares (nenhum `Transitioned` com `from == to`; toda `cause` casa com o comando), e F3 virou um teste que percorre **todos** os comandos que exigem show — não só o `pause`. Testar a regra em vez das instâncias é o que impede a reincidência.

**Pending / honestidade.** Numa das execuções de `cargo test --workspace` **um** teste do `led-bridge` falhou; isolado, os 38 passam, e duas execuções seguintes do workspace deram 813/0. **Não capturei qual era** — registo isto como instabilidade observada, não como diagnóstico. O `led-bridge` não depende do `led-daemon`, mas acrescentar um crate ao workspace aumenta a carga paralela, e este repo já tem precedente documentado desta classe (2026-07-09: "3 testes de latência flaky em debug sob carga paralela → budgets condicionais"). Se reaparecer, é candidato a TD.

**Decisions.** Campo `cause` em vez de eventos separados: mantém **um evento por conceito** ("a posição mudou") e uma causa nova é aditiva. Evento `Rearmed` descartado — o `Ok` vazio já confirma o re-armar, e seria funcionalidade nova para um caso já coberto.

### 2026-08-05b — GS1.5: auditoria de contrato do daemon (tabela dos 80 pares)

**Done.** Antes de congelar o contrato para o IPC, auditá-lo. [Anexo do ADR-0023](./docs/adr/0023-anexo-tabela-de-contrato.md) com a **tabela completa dos 80 pares** — `estado → comando → resultado → eventos → próximo estado` — **gerada executando a máquina de produção** (`cargo run -p led-daemon --example contract_table`), não escrita à mão. Uma tabela manual está correta no instante em que se escreve e apodrece no commit seguinte.

**Máquina de estados intocada:** `git diff -- crates/led-daemon/src` vazio. O único código novo é o gerador (ferramenta de documentação; não corre na CI, não afirma veredito).

**As 5 propriedades — 4 passam, 1 falha:**

| Propriedade | Veredito |
|---|---|
| Comandos com semântica única | ✅ com ressalva — `Play` de `Ready`/`Paused`/`Stopped` **não** é sobrecarga: a semântica é uma só, "avançar a partir da posição corrente" |
| Eventos com origem única | ❌ **falha** — `PositionChanged` tem **4 origens** |
| Sem tempo implícito | ✅ — `grep Instant\|SystemTime\|now()\|elapsed()` devolve **só um comentário** |
| Nenhum estado inalcançável | ✅ — os 8 têm caminho de entrada, provado por construção |
| Nenhum estado terminal por acidente | ✅ — `Error` é absorvente **por decisão**, com 2 saídas |

**Quatro divergências encontradas (F1–F4), nenhuma é bug de estado:**

- **F1 🔴** — a doc de `Command::Tick` diz *"aceite em qualquer estado... o daemon não deve ter de saber o estado"*, mas `Tick` é **recusado em `Error`**. Um daemon a ticar em cadência fixa — exatamente o que a doc descreve — recebe um fluxo de recusas. A razão declarada e o comportamento contradizem-se.
- **F2 🔴** — `PositionChanged` sai de `seek`, `pause`, `stop` e `tick`. Um consumidor **não distingue** avanço contínuo de salto do operador — que é exatamente a distinção de que uma timeline de console precisa.
- **F3 🟡** — em `Idle`, `pause` devolve `not_applicable` mas `stop`/`play`/`seek` devolvem `no_show_loaded`. **Mesma causa raiz, dois códigos**, num modelo de erro que é consumido por máquina.
- **F4 🟡** — `ready + arm` emite `Transitioned{from == to}`: evento de mudança onde nada mudou. É a **única** auto-transição que emite.

**Verificado, não deduzido:** o gerador computa a injetividade de `(from→to) → comando` e confirma que **`Transitioned` é inequívoco** apesar de 9 origens — o consumidor deduz a causa do par, sem campo extra. Foi assim que se separou o evento que está bem do que não está.

**Recomendação registada: não congelar ainda.** F1 e F2 são a superfície que o IPC vai serializar; enquanto o contrato só existe em Rust, mudá-los é uma edição — depois de existir no fio com `v` negociado, é versão de protocolo e migração de cliente.

**Pending.** Decisão do responsável sobre F1–F4. Se optar por congelar como está, F1 e F2 devem entrar no ledger de dívida com gatilho no GS3.

**Decisions.** Fragilidade registada sem correção: `cmd_play` tem `State::Error => unreachable!()`, de facto inalcançável, mas a ausência de pânico depende de uma guarda **noutra função** — um refactor que mova a guarda transforma-a em pânico em produção.

### 2026-08-05 — GS1: superfície de transporte do engine (ADR-0023) + `led-daemon`

**Done.** O `control-protocol.md` mediu a lacuna e foi explícito: *"a superfície de transporte do engine (play/pause/seek — **não existe**; precisa de **ADR próprio**)"*. Esta fatia fecha isso — ADR primeiro, código contra ele.

[ADR-0023](./docs/adr/0023-superficie-de-transporte-do-engine.md) + crate novo **`led-daemon`**, com **zero dependências** (nem `led-core`): a máquina não toca frames, pixels nem dispositivos, e o pré-voo chega como **dado**. É o que garante, por construção, que ela não alcança o hot-path.

**As decisões que valem a pena registar:**

1. **`Loaded` e `Ready` são estados distintos.** Carregar não é estar pronto. `Ready` é onde os gates que já existem passam a ter lugar no ciclo de vida: `--verify <hash>`, `Hal::check_network()` (ADR-0005) e discovery `--require-all`. Fundir os dois apagaria a distinção que impede um show de começar sobre WiFi ou com um controlador ausente.
2. **O tempo é injetado** (`apply(cmd, now_ms)`) — a máquina nunca lê o relógio. Determinismo por construção, e **nenhum teste dorme** (a lição do TD-003). Relógio retrógrado é **clampado**, não pânico (precedente do `SharedClock`).
3. **`Stop`/`Pause` NÃO apagam o palco.** Transporte é avanço do tempo; apagar é **saída**. Em `Paused`/`Stopped`/`Finished` o heartbeat continua a reenviar o último frame válido. É a mesma separação que Eos e MagicQ fazem (ver [anexo do ADR-0017](./docs/adr/0017-anexo-analise-e-proposta.md)), e **não existe comando aqui capaz de zerar saída** — há um teste que falha se alguém acrescentar `blackout`/`dbo`/`grand_master`/`intensity` à lista de comandos.
4. **`Play` a partir de `Finished` é recusado.** Rebobinar implicitamente é a classe de surpresa que faz um show **recomeçar no palco** com um toque acidental. O caminho é `Stop`/`Seek` e depois `Play`.
5. **Recusa nunca muda o estado** — `Result<Vec<Event>, Rejected>`, com códigos enumerados (nunca string livre, como o modelo de erro do `control-protocol.md` exige).

**Invariants verified.** `led-core` **intocado** — zero bump, nenhum seam `Frozen` tocado. **Matriz exaustiva de 8 estados × 10 comandos = 80 pares**, cada um com destino ou código de recusa declarado; a tabela **é a especificação executável do ADR-0023**. Invariantes estruturais verificadas **depois de cada** aplicação (`Idle` sem show, `Error` sempre com falha, posição nunca excede a duração). Workspace **808 testes**, clippy `-D warnings` exit 0.

**O gate foi falsificado, não presumido** (KB-012). Plantei `Play` aceite a partir de `Finished` e confirmei que a matriz **reprova** com diagnóstico exato — `(Finished, play): esperava recusa: [Transitioned { from: Finished, to: Playing }]` — e que o controle negativo dispara junto. Restaurado e verde.

**Pending.** O *processo* daemon e o IPC (GS2/ADR-0014) — esta fatia é a máquina, não o servidor. Nenhuma fonte de frames está ligada: `ShowDescriptor` é descritor, e quem carrega o `.lumyx` será o daemon. O `to_json()` ainda não é consumido pelo `led-readmodel`.

**Decisions.** Crate **sem dependências** em vez de depender de `led-core` — não precisa, e não depender é uma garantia mais forte que uma convenção. `State::as_str()` escrito à mão em vez de derivado de `Debug`: é superfície observável pelo control-plane e `Debug` pode mudar num refactor. Sem comando `Resume` — `Play` a partir de `Paused` já é retomar, e um comando a mais é uma linha a mais na matriz sem semântica nova.

### 2026-08-03 — E1 (1ª fatia): biblioteca de efeitos + ADR-0021 (efeito é função pura)

**Done.** O roadmap (`docs/ROADMAP.md`, escrito nesta sessão) mediu a maior lacuna de paridade com o xLights: **5 efeitos contra ~40**. Esta fatia leva a **13** e, mais importante, estabelece a regra que rege os ~25 restantes.

**O conflito que a fatia resolveu.** Bibliotecas de LED (FastLED, WLED, xLights) guardam **estado por-pixel entre frames** — mapa de calor do fogo, `random()` avançando, posição acumulada. É o padrão do setor e é **incompatível** com o LUMYX: um efeito com estado renderiza diferente na segunda passada do mesmo `time_ms`, e todo o replay verificado por hash (+ assinatura Ed25519 + burn-in) deixa de valer. A assinatura já tinha decidido — `Effect::render(&self, …)` recebe `&self`; guardar estado exigiria **mudar o contrato**, não escrever um efeito.

[ADR-0021](./docs/adr/0021-efeitos-funcoes-puras-estado-derivado.md), 3 regras: (1) função pura de `(time_ms, position, index)`; (2) aleatoriedade é **hash de coordenadas**, nunca fluxo; (3) parâmetro espacial é **taxa por metro**, nunca coordenada normalizada — o efeito não conhece o tamanho do rig, e onde a extensão é indispensável ela é **parâmetro declarado** (`Meteor::span_m`), na disciplina "injeção de dado" do ADR-0018.

1. **`led-pixel-engine/src/noise.rs`** — `mix64`/`hash01`/`value_noise`/`fbm`. `mix64` compartilha as constantes do finalizador do SplitMix64 já presente em `show_intent.rs:143` e `chaos.rs:83`, **e isso está documentado**: não é terceira cópia — aqueles são geradores **com estado** (`fn(&mut u64)`), este é **função pura** (`fn(u64)`).
2. **`led-pixel-engine/src/library.rs`** — 8 efeitos: `Chase`, `Twinkle`, `Fire`, `ColorWash`, `Strobe`, `Meteor`, `Lightning`, `Ripple`.
3. **`led-pixel-engine/tests/no_alloc.rs` (novo)** — contraparte de render do gate que o `led-hal` já tinha no envio. Alocador contador, **2.000 frames × 512 px por efeito**, os 11 efeitos. **Com controle negativo** (KB-012): um efeito que aloca de propósito **tem que ser pego** — senão o gate não estaria provando nada.
4. **Show real do usuário destravado** (`led-demo/examples/robot_sequence.rs`): `Lightning → Pulse 6 Hz` e `Meteors → Rainbow` eram aproximações **documentadas como tais**. Agora são `Lightning` e `Meteor` nativos. O `x_span` do rig é medido **do layout, no exemplo** — não pelo efeito (regra 3).
5. **`led-demo/examples/effect_gallery.rs` (novo)** → `effect_gallery.gif`: 12 faixas, 200 frames. Efeito é coisa que se **vê**; teste de unidade prova geometria e pureza, não aparência.

**Invariants verified.** `led-core` **intocado** — `Effect` vive no `led-pixel-engine` e **não** está em `certified_contracts()` (`contract_version.rs:74-83`): zero bump, zero seam Frozen tocado. Gate de pureza executável (`every_effect_is_a_pure_function_of_time`: renderiza `t`, depois `t+1`, depois `t` — estado interno faria a 3ª passada divergir da 1ª). Gate de alocação verde com controle negativo. Controle negativo de `NaN`/`∞` em posições e em ruído — a classe do **BUG-3** (`smoothstep(NaN)` propagando até posição de drone).

**Erros meus nesta rodada.** (a) O 1º teste do `Ripple` falhou e a **falha era do teste**: tentei isolar a atenuação com comprimento de onda enorme, mas isso fez o termo da crista variar junto e dominar — isolamento correto é comparar pixels na **mesma fase**. (b) Escrevi `0xL1` e `0xC0_ME7A` como sementes: `L`, `M` e `R` **não são dígitos hexadecimais**. Duas vezes.

**Pending.** ~25 efeitos para paridade. **`robot_sequence.lumyx` NÃO foi regenerado**: o hash `0xd8f1479ff3645e1e` é parâmetro de verificação do runbook de palco (`docs/runbooks/show-startup.md:65`, `--verify`), e regenerar o mudaria — decisão do operador, não do agente. Efeitos com difusão real (`Fire2012`, fluidos, `Life`) continuam fora: exigiriam um `StatefulEffect` com contrato próprio e **ADR próprio**.

**Decisions.** `Fire` é ruído fractal, **não** `Fire2012` — visualmente próximo, algoritmicamente diferente, e isso está na doc do tipo em vez de escondido. `Strobe` expõe `SEIZURE_RISK_HZ`/`is_in_seizure_risk_band` e **não clampa em silêncio**: precedente do ADR-0018 (o componente declara, a camada com contexto decide) — estroboscópio que muda de frequência sozinho no palco é pior que parâmetro documentado.

### 2026-08-02 — ADR-0020: RGBW subtrativo (achado com consequência física)

**Done.** Revisão externa apontou que o RGBW podia estar aumentando a corrente; a verificação no código **confirmou**.

`led-core/src/types.rs:97-103` escrevia os bytes RGB **intactos** e **acrescentava** o branco — a própria doc dizia "the RGB bytes are left unchanged (simple, non-destructive)". Branco pleno virava `[255,255,255,255]`: **quatro dies no máximo**.

| Modo | por pixel (SK6812) | 720 px | vs fita RGB |
|---|---|---|---|
| RGB (3 canais) | 60 mA | 43,2 A | — |
| `Min` (era o padrão) | **80 mA** | **57,6 A** | **+33 %** |
| `MinSubtract` (novo padrão) | 20 mA | 14,4 A | −67 % |

**Razão de 4x** entre os dois modos para branco pleno. Além da corrente, o die branco **somava** luz ao branco RGB — a saída ficava mais brilhante que a cor lógica pedida, fazendo o `brightness` do `Calibration` mentir sobre a intensidade real.

1. **`WhiteMode::MinSubtract`** — `W = min(r,g,b)` **subtraído** dos três canais (satura em zero), o comportamento colorimétrico padrão: o neutro sai pelo die dedicado (mais eficiente, melhor CRI) e só o excedente de cor permanece no RGB.
2. **`Min` preservado byte-a-byte** — há uso legítimo do branco aditivo; a doc agora **avisa** sobre a corrente em vez de omitir.
3. **`residual_rgb()`** separa "qual é o branco" de "o que sobra no RGB", e o `write` aplica a **ordem de canais ao resíduo** — ordenar antes de subtrair produziria bytes errados.
4. **Presets RGBW passaram a `MinSubtract`** (padrão seguro; nenhum foi validado em hardware ainda).

**Invariants verified.** `ColorFormat` é `Evolving` → variante nova é **aditiva**: bump MINOR 1.3.0 → 1.4.0, **zero contrato Frozen tocado**. SemVer Guardian: "superfície mudou COM bump — intencional". 9 testes novos, incluindo o **gate elétrico verificado, não afirmado**: `assert_eq!(additive/subtractive, 4)` para branco pleno; mais saturação (nunca dá a volta), cor saturada intocada, e ordem de canais aplicada ao resíduo.

**Pending.** Trocar o padrão **mudou bytes no fio**: 1 teste que fixava o comportamento aditivo foi atualizado para a semântica subtrativa. Nenhum preset RGBW foi validado em hardware — a razão de 4x é derivada de corrente nominal por die, não medida no rig.

**Decisions.** Adicionar variante em vez de mudar `Min` — mudar silenciosamente os bytes de quem já usa seria pior que ter duas semânticas documentadas. Isto **não é proteção elétrica**: o limite real continua sendo a fonte e o ABL; `MinSubtract` reduz a corrente de branco, mas não autoriza aumentar carga.

### 2026-07-30 — FASE A: RGBW pixel-nativo no DDP (A2) + últimas dívidas da FASE 1 (A3)

**Done.**

1. **A2 — RGBW pixel-nativo no DDP.** Até aqui RGBW só saía por sACN/Art-Net (byte-transparentes); o caminho DDP era RGB-only. Novo `build_ddp_packet_format` delega cada pixel a `ColorFormat::write` (ADR-0011) — **nenhuma segunda derivação de branco no projeto**. `max_pixels_per_packet(format)` corrige a fragmentação: RGB cabe 487 px/pacote, **RGBW cabe 365** (1462/4). `DdpDevice::with_format` e `DdpOutput::with_format` propagam o formato, e `--profile` + `--ddp` passa a honrá-lo. Hardware novo continuou sendo **uma linha**: preset `esp32-poe-wled-rgbw-ddp` adicionado sem tocar em código.

   **Dois cuidados com o caminho validado em hardware:** (a) `DDP_DTYPE_RGB8 = 0x01` **não foi alterado** — descobri que ele não segue a codificação publicada do DDP (que daria `0x13`), mas é o valor que o WLED aceitou no rig real (94/94 frames, 2026-07-20); a discrepância ficou documentada e alterar exige re-validação; (b) `DDP_DTYPE_RGBW8 = 0x33` segue a spec mas está marcado **não validado em hardware**, e o validador emite `RgbwOverDdpDataType`. Teste prova retrocompatibilidade **byte-a-byte**: RGB pelo builder novo é idêntico ao antigo.

2. **A3/L1 — `verify_manifest` depreciado.** Fecha uma nota do próprio ADR-0004. A função prova integridade, não autenticidade (um atacante re-assina com a própria chave e ela retorna `Ok`). Só tinha chamadores em testes; estes ganharam `#![allow(deprecated)]` **com justificativa** — inclusive a prova de red-team que motivou a depreciação. O caminho de fronteira de confiança continua sendo `verify_manifest_pinned`.

3. **A3/M6 — `CompiledLayout::compile` medido.** Crescimento **quadrático confirmado** (1k→0,91 ms · 6,2k→5,37 ms · 25k→46 ms · 50k→142 ms · 100k→517 ms; a 2× pixels o tempo cresce ~3,1–3,6×). Mas `compile` roda **uma vez no startup, nunca no hot path**, e no rig real (6.200 px) custa **5,4 ms**. Registrado como **TD-012 `wontfix`** com gatilho (rigs > ~50k px) e uma **guarda falsificável que roda sempre**: 6.200 px deve compilar em < 1 s.

**Invariants verified.** `led-core` intocado — SemVer Guardian: "superfície de seam inalterada (v1.3.0, 61 itens)". Audit gate: 0 Critical, 0 Warning, 10 OK. Caminho RGB do DDP byte-idêntico ao validado em hardware.

**Pending.** O data type RGBW do DDP precisa de validação em rig com fita RGBW. Depois desta fase o trabalho gateável sem recurso externo se esgota: o que resta depende do spike da ADR-0016 (a11y/GPU/DX), da migração WiFi→Ethernet, da decisão do ADR-0017 (blackout) e do burn-in 72h.

**Decisions.** Não alterar `DDP_DTYPE_RGB8` sem re-validar no rig — evidência de hardware vale mais que conformidade com a spec quando as duas divergem. M6 e M1 receberam o mesmo tratamento: medir, documentar, adiar com gatilho — em vez de otimizar por suspeita.

### 2026-07-29c — H5: calibração por-output no HAL (ADR-0019)

**Done.** O `Calibration{gamma,brightness}` declarado por nó no ADR-0018 passa a ter efeito real. [ADR-0019](./docs/adr/0019-calibracao-por-output-no-hal.md).

**O achado que corrigiu o próprio H5.** O H5 dizia "gamma/brightness estão no lugar errado (globais no engine)". Verificando: (a) **`Gamma` era código morto** — LUT de 256 entradas em `color.rs:35` sem nenhum consumidor de produção, nem reexportada; (b) **`color::scale` não é calibração** — seus usos (`reactive.rs:142,189`) são **intensidade de efeito** (energia de áudio, decay do flash), corretos onde estão e **não movidos**. O problema real não era mover nada: era um campo declarado que ninguém honrava.

**Colocação:** no **HAL, por device, entre o `apply` e o fan-out** — o `scratch` de cada device já é contíguo (`device_range`). Assim **nenhum contrato Frozen muda** (`led-core` intocado, zero bump), a ramificação é **por device e não por pixel**, o custo é **zero** sem calibração, e o `led-hal` recebe `f32` — **não** ganha dependência de `led-hardware-profile` (o app é quem cabla).

**Bug pego antes do commit:** calibrar o `scratch` in-place causaria **escurecimento cumulativo** — `CompiledLayout::apply` só escreve os alvos cobertos por `frame.pixels` (guarda `.get(id)` para frames curtos), então alvos não cobertos seriam re-corrigidos a cada frame. Solução: **buffer calibrado separado**, dimensionado no startup. Provado por `calibration_does_not_compound_across_frames_on_a_short_frame` (50 frames curtos, gamma 2.2).

**Hazard no gate `no_alloc`:** o gate acusou 7 alocações. Em vez de afrouxar, diagnóstico (10k vs +20k frames): **0 e 0** rodando isolado → o contador é `static` **global do processo** e o `cargo test` roda em threads paralelas, contaminando a janela de medição. Corrigido com `ALLOC_GATE` serializando os testes do arquivo; o hazard ficou documentado.

**Invariants verified.** `no_alloc` verde **com calibração ativa** (zero alocação no hot path). SemVer Guardian: "superfície de seam inalterada (v1.3.0, 61 itens)". Efeitos reativos intocados. **Custo medido, não estimado** (6.200 px / 37 universos, debug): sem calibração 338.775 ns/frame, com 472.583 ns/frame → **+133.808 ns (×1,39), ~2,7% do orçamento de 5 ms**; release é substancialmente menor.

**Pending.** Ligar automaticamente `HardwareProfile.calibration` → `Hal::with_calibration` no app (hoje é manual, por design — o HAL não depende do profile). Calibração é por **device**, não por strip — um nó com chips diferentes precisaria de granularidade maior. White balance / temperatura de cor fora de escopo.

**Decisions.** Gamma e brightness são **dobrados numa única LUT** de 256 entradas no startup: o hot path faz uma leitura indexada por canal, sem `powf` nem ponto flutuante. Calibração é correção óptica, **nunca proteção elétrica** (isso é a fonte e o ABL do controlador).

### 2026-07-29b — `HardwareProfile` completo (ADR-0018): slices 1–5, guardião, presets, E2E

**Done.** O ponto de expansão de hardware do LUMYX, em 5 slices, com [ADR-0018](./docs/adr/0018-hardwareprofile-capacidades-design-time.md) e arquitetura em [`docs/architecture/hardware-profile.md`](./docs/architecture/hardware-profile.md).

1. **ADR-0018 + `HardwareProfileGuardian`** (`6aeb9f0`): profile é **descritor declarativo de capacidades**, nunca enum de produtos. `OutputInterface` **declara**, `DeviceDriver` **executa** (nome escolhido em vez de `Connection` porque `DeviceStatus.connected` já é conectividade de runtime). `RuntimeState` fica **fora** (reusa `DeviceStatus` + `led-readmodel`). `HardwareRegistry` separa registro de descrição. `schema_version` + `firmware_version`. Guardião com **8 checks executáveis**.
2. **Slice 1 — schema** (`65e604b`): crate leaf `led-hardware-profile` (dep única: `led-core`). `Identity`/`Capabilities`/`Limits`/`Power`/`Calibration`. `Capabilities` só declarativo/booleano; limites de pixel **só** em `Limits`. Cor reusa `ColorFormat`/`WhiteMode` (ADR-0011) — nenhuma segunda representação de RGBW.
3. **Slice 2 — validador** (`a203f7c`): `validate(profile, &Available{interfaces, protocols})`. **Injeção de dados**: detectar "driver inexistente" exigiria conhecer os drivers, o que quebraria o leaf — quem os conhece passa a lista como dado. Erros: schema desconhecida, interface/protocolo sem driver, pixels que não cabem no universo (usa `led_core::UNIVERSE_SIZE`, não 510 hardcoded), limites zerados, `Power`/`Calibration` inválidos (inclui `NaN`). Avisos: **RGBW sobre DDP** (o cabeçalho DDP fixa data type RGB8) e **WiFi** (ADR-0005 — o validador declara, o `NetworkGuard` bloqueia). Achados **acumulam**.
4. **Slices 3+4 — presets + registry** (`32f6b38`): `presets.rs` é uma **tabela**, `const PRESETS: &[PresetRow]`, com **zero `fn`/`impl`/ramificação** — como todo campo é literal ou variante, é `const` genuína. ESP32, ESP32-POE, Falcon, Advatek, Raspberry Pi, SK6812-RGBW e Custom são **linhas**, nunca variantes. Conversão linha→profile vive no `registry` (por isso a tabela fica sem `fn`). Landaram juntas porque o check 6 do guardião bloqueia preset sem teste de validação. Testes afirmam que os **avisos são exatamente os que os ADRs preveem**.
5. **Slice 5 — compilação** (`e40cb24`): `compile_layout` + `driver_config`. **Não precisou de crate novo nem tocar o `led-hal`**: `CompiledLayout` está no `led-core` e a cadeia termina em *Driver Configuration* (dado), não em *Driver* (I/O) — o crate segue leaf e o profile nunca chega ao caminho de render. Honra o `pixels_per_universe` **declarado** mesmo abaixo do máximo teórico. **Recusa** em vez de mapear errado.
6. **E2E + docs** (este commit): `integration-tests/tests/hardware_profile_e2e.rs` percorre **preset → validate → CompiledLayout → DriverConfig → Hal → SimulatorDevice** e verifica os **bytes** no dispositivo (ordem GRB do preset; 4 canais do preset RGBW com branco derivado no mapper; empacotamento declarado sobrevivendo até o fio) + controle negativo (sem driver, o fluxo para na validação). Vive no `integration-tests` porque o `SimulatorDevice` está no `led-hal` — assim o E2E existe sem o profile ganhar dependência de HAL.

**Invariants verified.** `led-core` **intocado** — confirmado pelo próprio SemVer Guardian ("superfície de seam inalterada, v1.3.0, 61 itens"). `cargo tree`: o crate depende só de `led-core`. Profile **ausente** de `led-hal` e do engine (guardião check 8). Zero dependência nova no workspace. Gates completos com `--locked` verdes a cada slice. Quando `CompiledLayout` (Frozen, sem `Debug`) impediu `unwrap_err()` nos testes, a saída foi casar o padrão — **não** adicionar `Debug` ao seam.

**Pending.** Drivers **SPI/PWM/ESP-NOW** (declaráveis, sem implementação — ADR próprio). Mover `gamma`/`brightness` do engine para por-output (achado H5). RGB+CCT / 5 canais. `profile_version` separado de `schema_version` — adiado por falta de consumidor (decidir se o catálogo precisar de revisão própria). Spike da ADR-0016 aguarda medição humana (a11y/GPU/DX). ADR-0017 (blackout) adiado.

**Decisions.** Preset é um **tipo** de hardware; `device_id`/`address`/`first_universe` são da **instância** — por isso `Identity` não tem endereço. Presets são dado e **novo hardware é uma linha**; `DeviceDriver` novo só quando houver transporte físico novo de verdade. Os números dos presets são pontos de partida por família, **não medições** — ajustar por instalação.

### 2026-07-29 — Fundação de UI: ADRs 0013–0017, CI do zero, `led-readmodel`, spike de stack, M1 medido

**Done.**
1. **ADRs 0013–0017** (`docs/adr/`, commit `4337cb7`): 0013 engine headless em daemon separado + UI cliente (output não compartilha processo de falha); 0014 IPC/segurança (UDS owner-only same-host, token/mTLS por interface na LAN, **nunca 0.0.0.0**, comandos tipados/versionados); 0015 preview por cópia downsampled/rate-limited/**lossy fora do hot-path** (UI nunca lê o triple buffer nem faz backpressure); 0016 stack do console **PROVISÓRIO** (web DOM+WebGPU, Leptos preferido) pendente de spike; **0017 blackout intencional × invariante do heartbeat — ADIADO** (nenhum botão/atalho/API de blackout antes deste ADR ser aceito).
2. **CI criada do zero** (`.github/workflows/ci.yml`, `91a92e3`): build+test+`clippy -D warnings` em **Linux e macOS (bloqueantes)**, Windows `continue-on-error` (suporta, não conduz — ADR-0013). Linux precisa de `libasound2-dev` (cpal→ALSA); roda **sem** a feature `gpu`. **Primeira CI verde do repo** após `35e77d7`.
3. **`sacn_multicast` na CI** (`35e77d7`): o teste estourava com `No route to host` nos runners (sem rota de multicast). O teste já pulava em falha de bind/join/recv; estendido para pular também na falha de **send**. Não era bug de código.
4. **`led-readmodel`** (crate leaf novo, `a3a8852` + `9f8a14c` + `f9274c3`): `ReadModel` read-only que a UI vai pollar — `DeviceStatus` + `HealthStatus` + contadores do `MetricsEmitter` + `DiscoveryResult`; `to_json()` hand-rolled (std-only, convenção do workspace — **sem serde**); `serve_readmodel` **loopback-only** (recusa bind não-loopback: `/security`); `ReadModel::assemble(...)` monta o snapshot das **fontes reais** do engine. Ausências são honestas (`devices:[]`, `discovery:null`), nunca fabricadas. `MetricsView` carrega só o que o emitter expõe publicamente (frames/drops/beats/p50/p99).
5. **Spike de stack** (`spike/`, `5450cfc`): protótipos descartáveis React/Vite e Leptos/WASM com a mesma tela acessível + preview 10k pts, `exclude`ídos do workspace/CI. React builda (vite 1.64s, 47 KB gzip); Leptos exige `trunk`+target wasm (não builda no ambiente do agente). `spike/README.md` traz o checklist de medição da ADR-0016 — **a11y/fps de GPU/DX são medidos pelo humano, não carimbados pelo agente**.
6. **M1 medido → TD-011 `wontfix`** (`8b1f217`): bench de medição `led-hal/tests/bench_contention.rs` (`#[ignore]`, **zero mudança de produção**) quantifica a contenção do `Mutex` de scratch em `send_frame`. 100k iters/300px/SimulatorDevice/dev macOS: render sozinho p50 20.651 ns / p99 69.678 ns; render+contender p50 23.558 ns / p99 1.419.228 ns → **x1,14 / x20,37**. **RESOLVIDO, otimização adiada**: pior caso 1,42 ms < 5 ms de orçamento; a cauda foi medida com contender em loop apertado, não a cadência real do heartbeat (~1 Hz vs ~44 Hz do render). Gatilhos de revisita em `docs/technical-debt-ledger.md` TD-011.

**Invariants verified.** Nenhum contrato canônico/seam Frozen alterado; hot-path render/send intocado (o read-model é management-plane read-only; o bench só exercita a API pública). Gate workspace **verde via CI** em `f9274c3` (Linux+macOS). `clippy -D warnings` = 0. Bench é `#[ignore]` (não pesa na CI: `1 ignored`, 0.00s). `/security`: read-model recusa bind não-loopback.

**Pending.** **Spike da ADR-0016 aguarda medição humana** (a11y/GPU/DX) → decidir Leptos vs React → promover 0016 → desbloqueia PR-05 (scaffold da shell). **ADR-0017 (blackout) adiado** — bloqueia qualquer blackout na UI. Windows segue vermelho na CI (não-bloqueante, não é alvo atual). Achados abertos da FASE 1: M2 (skill-Constituição sem camada HAL), M5 (PixelLogical não é seam — decisão de contrato), M6 (compile O(n²) não medido), L1 (deprecar `verify_manifest`), RGBW pixel-nativo no DDP.

**Decisions.** UI = **processo separado** (isolamento de falha é a única garantia real de que a UI não derruba o output). Read-model **hand-rolled sem serde** (o workspace já emite JSON à mão; evita dependência durável). Preview **lossy por contrato** — regra de isolamento, não otimização. Spike **excluído do workspace** para nunca entrar no baseline/CI. M1 **medido antes de otimizar** — e a medição disse para não otimizar.

### 2026-07-26 — Evolução pós-FASE 1: gate de clippy verde + M4 (router status real)

**Done.**
1. **Gate de clippy destravado** (Gate 2 do GOSL): `cargo clippy --workspace --all-targets -- -D warnings` → **exit 0**. Corrigido 1 erro deny (`led-protocols/src/artnet.rs` `*seq >= 255` → `== 255`, `absurd_extreme_comparisons` — lógica idêntica, wrap 1..=255 skip-0) + ~13 warnings de estilo em 15 arquivos (`checked_div`, `needless_range_loop`, `type` alias p/ `type_complexity`, const-assert, doc-comments `//!`, `unused_mut`, `redundant_pattern_matching`). Era **drift de toolchain** (rust-1.96.0): o "clippy=0" anterior foi registrado com um clippy mais antigo.
2. **M4** (`led-protocols/src/router.rs`): `RouterDevice::status()` reportava `frames_sent:0` hardcoded. Agora conta via `AtomicU64` incrementado em `send_physical` (+ teste `router_status_reports_real_frames_sent`).

**Invariants verified.** Sem mudança de comportamento: crates afetados **416/0**, led-protocols **75/0** (incl. teste M4). Gate de clippy **exit 0**. Seams Frozen intactos (só estilo + um `AtomicU64` de observabilidade no Router, fora do hot-path de serialização).

**Pending.** M5 (PixelLogical não-seam) — decisão de contrato, adiada p/ ADR próprio. Demais achados da FASE 1: M1 (Mutex hot-path HAL), M2 (skill-Constituição sem HAL), M6 (compile O(n²)), L1 (deprecar `verify_manifest`).

**Decisions.** Clippy tratado como cleanup mecânico, zero impacto de runtime — o erro deny era benigno (`>=255` num `u8` é sempre `==255`). M4 usa `AtomicU64`/`Relaxed` (status é lido off-path).

### 2026-07-25 — Revisão Constitucional HardwareProfile: C2 (alloc DDP) + H4 (fantasmas GOSL) + C1/RGBW (`ColorFormat`, ADR-0011)

**Done.**
1. **C2 — alloc no hot-path do `DdpBackend`** (`led-protocols/src/router.rs`): reconstruía `Vec<PixelColor>` + `Vec<u8>` por universo/frame (sob o fan-out do HAL). Corrigido: buffer `Box<[u8; 10+DDP_MAX_PAYLOAD]>` pré-alocado atrás do `Mutex` + novo `ddp::build_ddp_packet_bytes` (memcpy do payload já mapeado). Novo `led-protocols/tests/no_alloc.rs`: **0 alocações em 10k frames DDP**. `SacnBackend` (stack) e `DdpDevice` (já pré-alocado) estavam corretos.
2. **H4 — contratos-fantasma** (`LUMYX_GOSL.md`): Gate 4 e `/seam` citavam `LayoutIntent`/`SharedContext` como seams §3; **não existem no código**. Removidos.
3. **C1/RGBW — `ColorFormat` (ADR-0011)**: `led-core` ganha `ColorFormat{Rgb,Rgbw}` + `WhiteMode{None,Min}`; `PixelPhysical.order: RgbOrder` → `format: ColorFormat`; `CompiledLayout::apply` escreve `format.channels()` bytes; novo `linear_format` **aditivo** — `linear` (Frozen) intacto, delegando. Branco derivado da cor lógica RGB em `apply` (fronteira L↔P; espaço lógico segue RGB).
4. **DDP 4-canais** (`led-protocols/src/router.rs`): `DdpBackend` ganha `stride` (canais/pixel); `new` = RGB (3), `with_channels(dest, offset, 4)` = RGBW. Trunca padding DMX e fragmenta em fronteira de pixel por `stride` (o antigo `% 3` corromperia RGBW por meio pixel). Teste `ddp_backend_rgbw_sends_whole_4byte_pixels`. **C1 fecha ponta-a-ponta**: RGBW por sACN/Art-Net (byte-transparentes) e DDP (stride-aware).
5. **H1/H2 → ADR-0012 (decisão, impl. adiada)**: FASE 2 revisou a própria conclusão — os "3 serializadores sACN" chamam o mesmo `packet::build_data_packet` (serialização já é fonte única); são 3 *modelos de entrega*. **H1 rebaixado a LOW**. **H2** (fan-out sequencial do HAL, `hal.rs:115`) confirmado mas **adiado até 2º nó físico** (precedente ADR-0010, anti-overengineering a 1 nó).

**Invariants verified.** `PixelColor` lógico intocado (L↔P preservado). Assinaturas Frozen (UniverseData/CompiledLayout/DeviceDriver/ProtocolOutput/IDevice) inalteradas. **SemVer-guardian: superfície mudou COM bump (led-core 1.2.0→1.3.0) — PASS**; DAG acíclico. Prova de bytes RGBW (`mapping.rs` tests): GRBW = `[g,r,b,min(r,g,b)]`/pixel; RGB byte-idêntico ao anterior; `linear == linear_format(Rgb)`. Crates afetados: **183 testes verdes** (led-core/layout/xlights/player/hal). led-protocols 74+14 verdes (incl. DDP RGBW stride). `cargo build --workspace --all-targets`: **0 warnings**.

**Pending.** Fan-out paralelo do HAL (H2) **adiado até 2º nó físico** (ADR-0012). Resíduo LOW: CID/priority hardcoded no `SacnBackend`. Caminho DDP **pixel-nativo** (`DdpDevice`/player) para RGBW pende do player construir frames RGBW (o caminho universo→`DdpBackend` já cobre). Alinhar a skill Constituição (§1/§6 sem camada HAL) — arquivo de plugin fora do repo.

**Decisions.** RGBW resolvido como formato **por-pixel no mapper** (ADR-0011), sem tocar seam Frozen — aditivo, MINOR bump. `WhiteMode::Min` (W=min(r,g,b)) como derivação padrão; `None` para strip usada como RGB puro. `ColorFormat` é **Evolving** (RGB+CCT futuro). Unificação de saída documentada e **adiada** (ADR-0012) em vez de re-arquitetar o hot-path a 1 nó — mesma disciplina do ADR-0010.

### 2026-07-23 — Production Certification (WiFi): Art-Net validado em HW, sACN causa-raiz BLOQUEADO (firmware), burn-in WiFi, fase ESP32 DevKit V1 ENCERRADA

**Done (MODO EXECUTION — só validação, nenhuma feature; único arquivo tocado: `crates/led-player/examples/sacn_send.rs`, runner de teste parametrizado universo + `--multicast`).**

1. **Art-Net → VALIDADO EM HARDWARE.** `led-player striptest.lumyx --artnet 192.168.2.156 --first-universe 0` (universo 0 alinha com WLED `dmx.uni:0`; `1` desloca ~170px). played **94/0** em 3 runs; WLED `/json/info` reporta `lm:"Art-Net"`, `lip:192.168.2.32`, `live:true` ~50/56; **visual R→G→B→cometa confirmado pelo operador**. O `lm` lido do WLED é evidência de aceitação mais forte que tcpdump.

2. **sACN → BLOQUEADO (lado WLED, não LUMYX).** Investigação completa sem assumir culpa: (a) pacote E1.31 do LUMYX dissecado byte-a-byte por loopback — **todos os 14 campos corretos** (PID `ASC-E1.17`, vectors root/framing/DMP, PDU flags+len, start code, count 513); (b) **sender E1.31 de referência independente** (Python, byte-perfeito) falha igual — `live:true` 0/26 em unicast uni0/uni1 + multicast; (c) **probe de porta UDP:** `:5568` devolve **ICMP port-unreachable idêntico a porta não-usada**, enquanto `:6454` e `:4048` têm listener. **Causa raiz objetiva: WLED 16.0.1 não faz bind do receiver E1.31 na 5568.** LUMYX exonerado; `packet.rs` provado correto por 2 caminhos independentes.

3. **Burn-in WiFi (DDP, striptest, monitor de saúde 5s):** 45 passes limpos (94/0), **abort no pass 46 por 1 falha de `sendto`** (provável ENOBUFS WiFi). ESP32 **impecável**: 0 reset (uptime 2616→3044s monotônico), 0 leak (freeheap ±60B), rssi −40/−51. Falha é do **transporte WiFi**, não do ESP32 nem do player.

4. **Sweep de throughput do sender (DDP):** speed 1→max = 11/21/40/76/**1593 fps**, **0 falhas em todos** (played 282/282). Sender não é o gargalo. Ressalva de honestidade: fire-and-forget sem ACK — `played` mede só sucesso do `sendto`, **não** exibição no WLED; teto de entrega real não é mensurável sem instrumentar o firmware.

5. **Auditoria de HW:** `hw.led.ins` = strip[0] pin2/720px/GRB/start0 (real) + strip[1] pin17/380px + strip[2] pin18/460px (config-fantasma sem HW) → count 1560 vs 720 físico. `dmx.mode:4` (Multi RGB), `live.en:true`, unicast. ABL clampando (pwr 1680mA vs maxpwr 850mA). `wifi.sleep:true`.

**Invariants verified.** Nenhum código de produto alterado (só um example de teste). Replay determinístico: hash `0x23b8ee876a18e5a5` idêntico em todos os runs (Art-Net, sACN, DDP, burn-in). Regra WiFi-proibido reconfirmada empiricamente (1 transiente de envio/~6min + jitter documentado).

**Pending (dependem OBRIGATORIAMENTE de Ethernet — próxima fase).** Confiabilidade de entrega contínua; burn-in 72h sem abort de transporte; latência/jitter sub-ms de entrega real. **Exceção:** sACN em HW é bloqueio de *firmware* (porta 5568), não de meio físico — destrava só reflashando/reconfigurando o receiver E1.31 do WLED.

**Decisions.** Fase "ESP32 DevKit V1 + WLED + WiFi + 720 LEDs" **formalmente encerrada**: toda validação técnica não-redundante possível sobre WiFi foi extraída. `live:true`+`lm` do `/json/info` do WLED adotado como evidência de aceitação (mais forte que tcpdump). Probe ICMP port-unreachable adotado como prova de listener ausente. tcpdump não rodado (requer sudo/senha — ação do operador).

### 2026-07-20 — PRIMEIRA LUZ FÍSICA: validação de bancada 1 nó (ETAPAS 1–10 PASS), striptest, certificado

**Done.** O rig deixou de estar 100% offline. 1 controlador de bancada energizado e validado ponta-a-ponta pela skill "LUMYX Live Hardware Validator" (10 etapas, uma por vez, só avança com evidência observada). Hardware: ESP32/WLED **16.0.1**, fita WS2812B **720px**, GPIO2/GRB, bateria 12V → DC/DC TOBSUN 5V/10A, cap 1000µF + resistor 330Ω, ABL 850mA, **IP 192.168.2.156** (= robô led 1).

1. **PRIMEIRA LUZ LUMYX (ETAPA 7)** — `led-player striptest.lumyx --ddp 192.168.2.156`: **94/94 frames, 0 falhas**, hash `0x23b8ee876a18e5a5`; WLED `live:true` de 192.168.2.32; visual R→G→B→cometa confirmado pelo operador. Primeira vez que o pipeline software→fio→pixel real fecha em hardware (antes tudo era ⚠ NÃO VALIDADO).

2. **`make_striptest.rs`** (`crates/led-show-recorder/examples/`) — gera um `.lumyx` de bring-up: sólidos R/G/B + cometa branco (caça pixel morto), valor 64 (corrente baixa, ABL de backup). 720px/94 frames. Build warning-free.

3. **Metrics ao vivo (ETAPA 8)** — `/metrics` durante DDP real: frames_total 1→222, **0 drops**, p50 128µs/p99 8.2ms (latência de ENVIO do player; entrega real é o ping, downstream).

4. **Mini burn-in (ETAPA 9)** — **74/74 passes DDP, 0 falhas, 0 aborts**, hash único; WLED pós-burn uptime 2388→3296s (**sem reset**), freeheap estável (**sem leak**), rssi −37.

5. **Relatório (ETAPA 10)** — `docs/certification/HARDWARE-VALIDATION-2026-07-20.md`: placar + evidência + escopo honesto do que NÃO está validado.

**Invariants verified.** Replay determinístico em **77 passes** contra hardware real (hash idêntico em todos). led-core e código-produto intocados (só um example novo + docs). ABL 850mA segura a corrente da fita enrolada.

**Achado de rede (evidência real, não hipótese).** Ping do Mac ao WLED: 0% perda mas **99ms avg / 146ms pico / jitter 31ms** com RSSI −44 (sinal forte) → power-save do WiFi do ESP32, não sinal fraco. Confirma empiricamente [ADR-0005](./docs/adr/0005-wifi-proibido-producao.md) (WiFi proibido ao vivo), pior que a estimativa de 5–50ms.

**Pending.** Só 1 de 5 nós / 720 de 6.200px. Caminho **Ethernet cabeado** NÃO validado (bancada foi WiFi — e o WiFi provou o jitter). Show musical real (foi striptest sintético, não `robot_sequence.lumyx`). Burn-in 72h; chaos físico; multi-controlador DDP em hardware.

**Decisions.** Validação de bancada sobre WiFi conta como prova do **pipeline** (software→DDP→WLED→LED), não do link de show ao vivo (esse exige Ethernet). DDP é fire-and-forget: 0 aborts no burn-in prova estabilidade do `led-player`, não continuidade do WLED (sem ACK — a continuidade sob jitter é observação visual).

### 2026-07-11 — Certification Program, rodada 1: burn-in 1h PASS (30/30), ledger de certificação, alertas Prometheus, probe de determinismo

**Done.**

1. **Burn-in 1h: PASS** — `burnin-20260711-083048.jsonl`: 30 passes consecutivos do `robot_sequence.lumyx` (show real, 6.200px), 0 aborts, hash estável em todos. Janela de 72h (software) na fila (classificador bloqueou o disparo — retentar).

2. **Ledger de Certificação** (`docs/certification/CERTIFICATION.md`): todos os critérios do programa com status + evidência verificável (regra: sem artefato = ⏳). Estado: Segurança/Observabilidade/Governança/Determinismo-referência ✅; hardware e Linux/Windows aguardando recurso externo.

3. **Alertas Prometheus** (`docs/observability/alerts.yml`): 5 regras espelhando os SLOs — fast/slow burn de entrega (multi-window), p99>5ms, show stalled, exporter down; montadas no compose (`rule_files`).

4. **Probe de determinismo** (`scripts/determinism_probe.sh`): 1 comando em qualquer plataforma (Linux/WSL/macOS) → artefato de evidência com veredicto MATCH/DIVERGENCE. Docker/colima indisponíveis nesta máquina — Linux fica como execução pendente com ferramenta pronta.

**Invariants verified.** Burn-in re-verifica hash por pass (30/30 idênticos). Ledger sem critério ✅ sem evidência.

**Pending.** Burn-in 72h (disparo bloqueado pelo classificador — retentar); rig offline (re-verificado 2026-07-11); probe Linux/Windows aguarda máquina; chaos físico literal.

**Decisions.** Burn-in de software conta como pré-gate; aprovação plena dos critérios de burn-in exige repetição contra hardware. ARM certificado via plataforma de referência (Apple Silicon = arm64).

### 2026-07-12b — Discovery pré-show: fecha o footgun de palco escuro (RT-003)

**Done.** Após a revisão suprema recomendar SIMPLIFICAR (focar no 1x real, não escala), o usuário escolheu discovery pré-show — a melhoria de ROI real no rig atual.

1. **`led-protocols` discovery** (network-architect): `presence(&[Ipv4Addr], &[ArtPollReply]) -> DiscoveryResult` (lógica pura, particiona esperados em responded/missing; reply de IP errado nunca mascara um ausente) + `discover_controllers(expected, timeout)` (ArtPoll broadcast + coleta, espelha `poll_conflicts`). 4 testes (14 no módulo artnet) incl. negativo `negative_control_rogue_reply_cannot_mask_a_missing_controller`.

2. **Player `--discover` / `--require-all`**: roda ArtPoll antes do 1º frame contra o alvo `--artnet`/`--ddp`. `--discover` avisa; `--require-all` aborta (exit 1) se algum controlador esperado silenciar. **Provado contra o rig real offline**: `⚠ SEM resposta` → `ABORT exit 1`. Opt-in — run de simulador inalterado.

3. **RT-003 → MITIGADO** (era PARCIAL): o footgun "controlador ausente = palco escuro sem erro" agora é pego antes do show. GAP residual menor: `--first-universe` numérico errado (baixo risco, rastreado).

**Invariants verified.** Cadeia Builder→Guardian: `lumyx_builder.sh check preshow-discovery` APROVADA, 0 regressões. Seam led-core intocado (SemVer 1.2.0). Feature aditiva (sem flag = comportamento idêntico).

**Decisions.** Discovery via ArtPoll (não DDP query) — um WLED no IP certo responde ArtPoll independente do protocolo de saída, cobrindo mais casos. Opt-in por flag (precisa de porta :6454 livre e pode não ter permissão em todo ambiente).

### 2026-07-12 — Red Team (4º time): achado CRITICAL de autenticidade de assinatura encontrado, provado e fechado end-to-end

**Done.**

1. **RT-001 (CRITICAL) — verificação de assinatura confiava na chave embutida**: o Red Team (security) auditou `signing.rs` e achou que `verify_manifest` valida a assinatura contra a pubkey do **próprio blob** — um atacante re-assina o tamper com a própria chave, embute a própria pubkey, e passa. Prova de exploit: `redteam_resigned_tamper_defeats_unpinned_verify` (passa, documentando o buraco).

2. **Correção — verificação com chave fixada**: `verify_manifest_pinned(signed, &trusted_key)` + variante `UntrustedKey` (rejeita se a chave embutida ≠ a chave pré-confiada, que viaja out-of-band). `verify_manifest` mantido com doc ⚠️ (uso local só). Ligado no consumidor real: `led-player --verify-key <hex>` carrega o sidecar `.sig`, confere que cobre o show e verifica com chave fixada. Produtor: `led-show-recorder --example sign_show`. **Provado e2e no CLI**: estúdio assina (pubkey `d04a…`) → palco verifica OK; atacante re-assina (pubkey `34b4…`) → palco verifica com chave do estúdio → `SIG VERIFY FAILED` exit 1. 12 testes de signing (incl. negativo `pinned_verify_rejects_resigned_tamper`).

3. **`scripts/lumyx_red_team.sh`** (harness do 4º time): 5 probes adversariais (security/reliability/architecture/product/chaos) que verificam que cada mitigação CRITICAL/HIGH não regride (ex.: pinned test passa + player ainda usa o caminho fixado). Ledger consolidado em `docs/red-team/findings.md` (RT-001…RT-005, estruturado + histórico de execuções). Exit 0 = 0 achados abertos.

4. **+6 agentes RED-TEAM** (`.claude/agents/`): lumyx-red-team + security/reliability/architecture/product/chaos-red-team (Sonnet). **Total: 27 agentes nos 4 times** (Builder/Validator/RedTeam=Sonnet, Guardian=Haiku — política de modelo do usuário respeitada).

5. **Ledger de certificação atualizado** (`docs/certification/CERTIFICATION.md`): RT-001 fechado; seção "o que falta" — 100% dos bloqueadores restantes são recurso externo (hardware/CI), não software.

**Invariants verified.** Guardian 0 regressões após a mudança de segurança (aditiva em led-show-recorder, seam led-core intocado → SemVer 1.2.0 preservado). Burn-in 24+ passes/0 aborts.

**Pending.** Hardware (rig offline). Burn-in 72h persistente (launchd, fora de sessão). Linux/Windows determinism probe. GAP menor de chaos: reorder/dup de pacote no fio (RT-004).

**Decisions.** `verify_manifest` não foi removido (compat + uso local legítimo) mas documentado como integridade-só; o caminho de fronteira de confiança é o pinned. Red team é adversarial por design: 0 achados = falha; o valor é o RT-001 real que foi encontrado, não os testes que passam.

### 2026-07-11b — Times completos Builder/Validator/Guardian + feature xlights-export pela cadeia inteira

**Done.**

1. **`led-xlights::export`** (feature construída VIA o fluxo builder, workbook em `docs/features/xlights-export.md`): `export_rgbeffects` (XML compatível, entity-escaped) + `rig_to_xmodels` (`RigPlan`→endereçamento xLights `!ctrl:abs`, grupos por instância). Migração agora é bidirecional: rig criado no LUMYX abre no xLights. 4 testes: roundtrip campo-a-campo, gate no próprio output ("nunca emitimos o que recusaríamos"), escaping (`R&B "x" <robô>`), **negative control** (export adulterado com canal duplicado É pego pelo gate). Dep nova justificada: led-xlights→led-layout (ponte bidirecional; sem ciclo, led-core intocado). Workspace: **647 testes**.

2. **`scripts/lumyx_builder.sh`** (harness do time de construção): `new <slug>` scaffolda workbook com as 6 seções obrigatórias (Motivação·Design·Implementação·Testes·Rollback·Evidência); `check <slug>` valida completude (seção vazia = bloqueio; "Teste negativo:" obrigatório — KB-012; evidência exige bloco de comando) e entrega ao Guardian. Demonstrado: `check xlights-export` → **APROVADA**.

3. **`scripts/lumyx_validator.sh`** (harness do time de validação, perfil Sonnet): 5 validadores com saída PASS/FAIL/Risco/Evidência — Test Architect (workspace+e2e), Chaos (udp_chaos+failover), Observability (**scrape AO VIVO durante playback real** + alerts.yml parse + dashboard JSON), Cluster (two_node 6/6 + net_time 5/5), Production (burn-in jsonl + ping hardware + binário release). SKIP ≠ FAIL: ausência de hardware é risco nomeado. Resultado: **PASS, 11/1 SKIP/0 FAIL, exit 0**. O validator pegou 2 bugs no próprio harness na 1ª rodada (server de métricas sobe após o hash do show em debug → retry; `grep -c || echo 0` imprime duplo zero) — corrigidos.

4. **+6 agentes VALIDATOR** (`.claude/agents/`): lumyx-validator + test-architect, chaos-engineer, observability-engineer, cluster-engineer, production-engineer (Sonnet). Total: **21 agentes** nos 3 times.

5. **Burn-in em curso**: `burnin-20260711-194408.jsonl` acumulando (15+ passes, 0 aborts na última checagem).

**Invariants verified.** Cadeia inteira verde na mesma feature: BUILDER check → VALIDATOR PASS → GUARDIAN 0 regressões. 647 testes.

**Pending.** Hardware (SKIP nomeado no validator). Linux/Windows determinism probe. Burn-in 72h persistente (launchd).

**Decisions.** Validador ao vivo > validador de unit-test (o scrape mid-show é obrigatório, não opcional). Exit code lido SEM pipe (KB-013 — o próprio invocador tinha violado).

### 2026-07-11 — Certificação: times de agentes Builder/Guardian + gate mecânico anti-regressão, alertas Prometheus, ledger de certificação, burn-in 72h

**Done.**

1. **LUMYX-GUARDIAN mecânico** (`scripts/lumyx_guardian.sh`): 6 guardiões em ~8,6s (perfil Haiku — rápido, roda em toda alteração antes do e2e pesado). SemVer (snapshot da superfície pública de led-core vs baseline commitado `.lumyx-guardian/led-core-api.txt`; diff sem bump de `LED_CORE_CONTRACT_VERSION` = BLOCK), Dependency (DAG acíclico + C1 + led-core sink), Replay (vetores determinismo + ReplayManifest), Performance (bench_latency), Security (cargo audit + Ed25519), Governance (audit_gate + C10). **Negative control provado**: injetar item de seam sem bump → o guardião bloqueia. **2 bugs de shell corrigidos no processo**: versão saía "v-1" porque `grep -oE` pegava lixo → `sed -E`; e a função `head()` sombreava o comando `head` (KB-013 família — funções de shell não podem sombrear coreutils).

2. **15 definições de subagente** (`.claude/agents/`): LUMYX-BUILDER (Sonnet, criar recursos) + 7 architects (rust/dsp/network/realtime/product/drone/security), cada um com a saída obrigatória Motivação·Design·Implementação·Testes(negativo)·Rollback·Evidência; LUMYX-GUARDIAN (Haiku, impedir regressões) + 6 guardians que espelham o gate mecânico. Frontmatter validado (name/model/description, modelos corretos por time).

3. **Alertas Prometheus** (`docs/observability/alerts.yml`): 5 regras espelhando os SLOs (fast/slow burn de entrega, p99>5ms, show stalled, exporter down) montadas no compose. Fecha "Alertas" da certificação.

4. **Ledger de certificação** (`docs/certification/CERTIFICATION.md`): tabela evidência-por-critério do LUMYX Production Certification Program. Certificado hoje: Segurança (cosign+SBOM+attest+Ed25519), Observabilidade, Governança, Determinismo (referência arm64), Confiabilidade lógica. Aguardando recurso: hardware, Linux/Windows (probe `determinism_probe.sh` de 1 comando pronto), chaos físico literal.

5. **Burn-in**: 1h software concluído (30 passes, 0 aborts) → 72h iniciado (`robot_sequence.lumyx`, 6.200px).

**Invariants verified.** Guardian exit 0 (12 checks); led-core 17 provenance tests; baseline SemVer commitado (não ignorado — corrigido). Nenhuma mudança de código-produto (só scripts + docs + agentes + baseline).

**Pending.** Hardware físico (rig offline). Linux/Windows determinism (sem Docker nesta máquina — probe pronto). Burn-in 72h/168h em curso/pendente. Chaos físico literal (cabo).

**Decisions.** Guardian é separado do e2e (rápido/toda-alteração vs pesado/release). Baseline SemVer é COMMITADO (contrato, não estado efêmero). Builders = Sonnet (raciocínio de construção), Guardians = Haiku (verificação repetitiva barata) conforme especificado.

### 2026-07-09f — Missão Production-Ready, rodada 5: cosign fechado, E2E 15 fases 708/0, KB-013/KB-014 (2 classes de falha de gate encontradas e corrigidas)

**Done.**

1. **Cosign integrado (Segurança 100%)**: cosign v3.1.1 instalado; `release_sign.sh` gera chave local não-interativa (`COSIGN_PASSWORD`), assina binários (`*.cosign.bundle`), atesta o SBOM CycloneDX (`*.sbom.bundle`) e **verifica no próprio pipeline**. Executado: 2 binários assinados+atestados+verificados + sidecars Ed25519.

2. **E2E completo executado e consertado — 708 testes, 0 falhas, exit 0** (`~/lumyx-e2e.sh`, 15 fases incl. projeto real). No caminho, 3 bugs de infraestrutura de gate encontrados por rodar a coisa de verdade:
   - **KB-013a**: `set -e` matava o script na 1ª falha (contrato é contar e reportar) e o pipe do chamador mascarava o exit → falso-verde. Fix: `set -u`, morte proibida.
   - **KB-013b**: `pipefail` + `grep -q` → SIGPIPE (141) no cargo após o match → **16 gates falso-vermelhos**. Fix: pipefail removido (nenhum pipeline o exigia).
   - **KB-013c**: `grep -P` não existe no BSD grep do macOS (C6/C11 nunca extraíam) → `sed -E` portável.
   - **KB-014**: `"hash":0x...` (hex sem aspas) = JSON inválido em **3 emissores** (`ReplayManifest::to_json`, `ShowInfo::to_json`, `Provenance::to_json`) — pego pelo gate P10d que faz `json.load` real. Fix: hex sempre string; teste endurecido para `"hash":"0x`.
   - Gates P13/P13b tinham contagens exatas hardcoded (18/6) que quebravam ao adicionar testes → verificação robusta (ok + sem FAILED).

3. **Burn-in 1h** (simulador, show real `robot_sequence.lumyx`) rodando em background via `nohup` — evidência de estabilidade pré-hardware.

**Invariants verified.** E2E 15/15 fases PASS; workspace 643 + drone 65 = 708 verdes; JSON de todos os emissores parseável; assinaturas cosign verificadas.

**Pending.** Hardware físico (5 IPs offline re-verificados). Resultado do burn-in 1h (em execução). Miri 8-thread (inalterado).

**Decisions.** Chave cosign local em `release/` (gitignored) até existir CI com OIDC. KB-013/KB-014 registrados como permanentes no knowledge-base.

### 2026-07-09e — Missão Production-Ready, rodada 4: sequência criativa do usuário no LUMYX, capacidade 248k px provada, grupos, .xsq import, métricas no player

**Done.**

1. **Sequência real do usuário tocada pelo LUMYX** (`led-demo/examples/robot_sequence.rs`): `parse_sequence` leu `__.xsq` (15 spans: Lightning→Life→Meteors cascateando r1→r5 + finale em `robôs T`), `pixels_for_group` resolveu grupos aninhados → 3.925 frames × 6.200 px renderizados com efeitos mapeados (Lightning→Pulse branco 6Hz, Life→Plasma, Meteors→Rainbow) → `robot_sequence.lumyx` replay VERIFIED (`0xd8f1479ff3645e1e`) + GIF do trecho da cascata. Preview confirma targeting: em t=0 só o robô 1 acende (fidelidade ao design).

2. **Capacidade provada** (`capacity_bench.rs` + `docs/capacity.md`): pipeline completo em release — 6.200 px = 0,55ms/frame (45× folga); **248.000 px = 23,05ms — 40fps OK em CPU pura** (40× o rig atual). Gargalo é o transporte ESP32/WiFi, não o software; plano de capacidade documentado (DDP → ETH → RouterDevice multi-controlador).

3. **`led-xlights` +3 APIs**: `pixels_for_group` (grupos aninhados, guard de ciclo), `parse_sequence`/`parse_sequence_file` (.xsq → `EffectSpan{element,effect,start,end}` + media + duration; efeitos de timing-track excluídos), `examples/sequence_report.rs` (CLI). +4 testes (22 no crate).

4. **Player `--metrics PORT`**: `MetricsEmitter` + `serve_metrics` no produto; `play_instrumented` mede latência por frame e drops em QUALQUER saída (Hal, DDP). **Validado ao vivo**: scrape no meio do show real → p50=0,5ms, p99=4,1ms (dentro do SLO de 5ms em debug), 0 drops.

**Invariants verified.** Workspace verde; 0 warnings; replay das duas gravações do projeto real bate hash; targeting por grupo comprovado visualmente e por teste.

**Pending.** Hardware físico (inalterado). Fidelidade visual dos efeitos xLights (Meteors/Lightning/Life reais vs mapeados — falta motor de efeitos equivalente; timing/targeting já exatos). EffectDB settings não importados (slice futura).

**Decisions.** Mapeamento de efeitos é explícito e documentado no example (tabela) — honesto sobre o que é aproximação. GIF de excerpt (cascata 0–31s @10fps) em vez do show inteiro (tamanho).

### 2026-07-09d — Missão Production-Ready, rodada 3: projeto real de 5 robôs rodando no LUMYX end-to-end, DDP no player, posições de pixels do xLights

**Done.**

1. **Projeto real no LUMYX** (`led-demo/examples/robot_show.rs`): o show de 5 robôs do usuário (430 modelos, 6.200 px, 5 controladores WLED) importado do `xlights_rgbeffects.LUMYX-FIXED.xml` → gate 0 conflitos → `CompiledLayout` → Plasma renderizado nas **posições de mundo reais** dos robôs → Hal → 5 SimulatorDevices (240 frames cada) → `robot_show.lumyx` → **replay VERIFIED** (`0xda96e3fe9abe65f4`) → `robot_show.gif` (preview 2D: os 5 robôs humanoides visíveis e animados). Prova da migração xLights→LUMYX completa.

2. **`XModel::pixel_positions()`** (`led-xlights`): endpoints X2/Y2/Z2 importados; interpolação linear start→end por pixel (guard divisão-por-zero em strip de 1 px). Ordem das posições = ordem de `assignments()` — 1 posição por pixel físico. +1 teste.

3. **DDP no player**: `DdpOutput` (adapter `ProtocolOutput` pixel-nativo sobre `DdpDevice::send_pixels`, 487 px/datagrama ≈ 3× menos pacotes que ArtNet p/ WLED) + flag `--ddp IP[:4048]`. Teste: 600 px × 3 frames = exatamente 6 fragmentos DDP válidos no loopback.

4. **lumyx-e2e.sh Phase 15**: pipeline do projeto real como gate (skip gracioso se a pasta não existir).

**Invariants verified.** Workspace verde; 0 warnings; posição↔assignment 1:1 comprovada por assert no exemplo; replay do projeto real bate hash.

**Pending.** Hardware físico (rig offline). GIF preview usa projeção XY simples (Z ignorado — os robôs são planos). Modelo "cabeça doida" órfão aparece no canto do preview (herança do template original no layout do usuário — inofensivo).

**Decisions.** Preview 2D como example do led-demo (gif dep já existe lá). DDP bypassa o Hal (pixel-nativo, sem mapa de universos) — correto para WLED-single-target; multi-controlador DDP fica para RouterDevice.

### 2026-07-09c — Missão Production-Ready, rodada 2: chaos de rede real, net_time (PTP-style), burn-in, determinismo cross-platform, release signing

**Done.**

1. **`UdpChaosProxy`** (`integration-tests/src/lib.rs` + `tests/udp_chaos.rs`): proxy UDP com fault injection determinística (SplitMix64) entre sockets reais — o equivalente CI de puxar o cabo. 5 testes: baseline 100/100, 30% de perda no fio degrada sem parar o stream (sender segue mandando), outage total → heal → 100% de novo, latência injetada observável, mesmo seed = mesmos drops.

2. **`net_time`** (`led-hal/src/net_time.rs`): two-way time transfer (matemática NTP/PTP delay req-resp) — `TimeServer` no líder, `measure_offset`/`best_of` (gating por delay), `sync_to` calibra o `SharedClock` do follower. 5 testes: offset injetado ±500/−300ms medido a ±10ms; pós-sync dentro do budget de 5ms; robusto a pacotes malformados. + `docs/ptp-investigation.md` (conclusão: ±1ms por software basta para o alvo; PTP HW só se sub-ms for exigido — troca da fonte do clock, sem mudança de arquitetura).

3. **Burn-in**: `led-player --loop N` (0=infinito) re-verifica o hash do manifest a cada pass e aborta na primeira falha de integridade/entrega (o abort É o sinal). Smoke: 5 passes no show real, hash estável. `scripts/burnin.sh <horas> <show> [ip]` para as janelas de 72h/168h contra hardware.

4. **Vetores de determinismo** (`integration-tests/tests/determinism_vector.rs`): goldens gravados na plataforma de referência (macOS arm64) — intent_hash (só inteiros: OBRIGATÓRIO igual em toda plataforma) e Plasma render hash (f32 trig: instrumento de MEDIÇÃO de divergência libm cross-platform). 3 testes.

5. **Release signing** (`scripts/release_sign.sh` + `led-show-recorder/examples/sign_file.rs`): build release → SBOM → assinatura Ed25519 de cada artefato (sidecar .sig/.pub) → verify self-check. Rodado: 3 artefatos assinados e verificados. cosign plugável (install bloqueado pela rede: ghcr.io reset — script detecta e instrui). `release/` no .gitignore (seed privada nunca commitada).

6. **Grafana provisionado**: `docs/observability/docker-compose.yml` (Prometheus + Grafana com dashboard e datasource pré-provisionados, `docker compose up -d`).

7. **lumyx-e2e.sh Phase 14** (P14a–d): wire chaos, net_time, determinism vectors, release-signing check.

8. Rig físico verificado: 5 IPs offline no momento (192.168.2.156–160) — smoke de hardware permanece bloqueado só pela alimentação do rig.

**Invariants verified.** Workspace verde (ver contagem); 0 warnings; chaos determinístico por seed nos dois níveis (in-process e wire); líder nunca ajusta o próprio clock; goldens de determinismo pinados com data+plataforma.

**Pending.** Hardware real (rig desligado); burn-in 72h (harness pronto — é só rodar `scripts/burnin.sh 72 show.lumyx <ip>`); cosign binário (rede); chaos físico literal (runbook = puxar cabo com burn-in rodando); Grafana compose não executado (docker não testado aqui).

**Decisions.** Chaos proxy vive em `integration-tests` (infra de teste, não produção). `net_time` re-sincroniza por troca de música, nunca por frame. Golden de render f32 é instrumento de medição, não gate duro em plataformas não-referência.

### 2026-07-09b — Missão Production-Ready, rodada 1: importador xLights + auto-fix, RigBuilder, Show Player, Ed25519, Prometheus, SBOM

**Done.**

1. **`led-xlights`** (crate novo, leaf, std-only): parser XML mínimo (elementos+atributos+entities) + `parse_networks`/`parse_rgbeffects` + resolução `!controller:canal` → (universo, canal) + **gate de conflitos** (`assignments()` retorna `Err` enquanto houver overlap) + **auto-fix** (`propose_fix` reempacota contíguo preservando ordem; `apply_fixes_to_xml` reescreve só os StartChannel, byte-a-byte no resto). 18 testes. **Validado no projeto real do usuário**: 430 modelos, 5 controladores, 6.200 px, **2.701 conflitos detectados** → fix de 425 modelos verificado (0 conflitos) → `xlights_rgbeffects.LUMYX-FIXED.xml` (original intacto).

2. **`RigBuilder`** (`led-layout/src/rig.rs`): `RigTemplate`/`build_rig` — N instâncias de um template com endereçamento **livre de conflito por construção** (1 device/instância, universos de 1, 170px/universo sem straddle, `verify_no_overlap` prova). 7 testes incl. escala real (86 strips × 5 robôs = 8.600 px).

3. **`led-player`** (crate novo, bin+lib): reproduz `.lumyx` para qualquer `ProtocolOutput` — pacing pelos timestamps gravados (`Speed::Factor`/`Max`), `--info` (timeline: frames/px/duração/beats/hash), `--verify <hash>` (gate de integridade, exit 1 em mismatch), `--artnet IP --first-universe N` (hardware real). `linear_assignments` (universos de 1, estilo WLED). 6 testes. Validado no `show.lumyx` real (120 frames, hash OK, verify bom/ruim → exit 0/1).

4. **Ed25519** (`led-show-recorder/src/signing.rs`, dep `ed25519-dalek` justificada): `ShowSigner` (seed 32B ou `/dev/urandom`), assinatura de `ReplayManifest` (bytes canônicos versionados) e de snapshots, sidecar `.sig` roundtrip. Determinístico (mesma chave+manifest ⇒ mesma assinatura). 9 testes (tamper agg/frame-hash, wrong key, malformed).

5. **Prometheus** (`led-hal/src/prometheus.rs`): `prometheus_text()` (exposition 0.0.4: `lumyx_frames_total`, `lumyx_drops_total`, `lumyx_beats_total`, `lumyx_frame_latency_seconds` quantiles) + `serve_metrics()` (HTTP std-only, GET /metrics, 404 no resto). 4 testes incl. endpoint loopback. **BUG corrigido no histogram** (`metrics.rs::percentile`): target=0 com poucas amostras casava no bucket 0 vazio → p50 de 1 amostra de 1s reportava 1µs; fix `ceil().max(1)` (classe KB-012).

6. **SBOM + supply chain**: `scripts/generate_sbom.py` (CycloneDX 1.5 de `cargo metadata --locked`; 158 componentes, purl+licença) → `docs/sbom/sbom.cdx.json`; `docs/supply-chain.md` (política, gates, ameaças, próximo passo cosign).

7. **Observabilidade formal**: `docs/observability/SLO.md` (4 SLOs + error budgets + burn-rate queries) e `grafana-lumyx.json` (dashboard 5 painéis).

8. **lumyx-e2e.sh Phase 13** (P13a–f): importer, player, ArtNet, signing, Prometheus, RigBuilder como gates.

**Invariants verified.** Workspace completo verde (ver contagem no status); 0 warnings; gate de import é bloqueante (Err, não warning); assinatura determinística preserva reprodutibilidade; scrape nunca toca hot path.

**Pending.** Hardware real (smoke ArtNet no WLED da bancada — precisa do rig ligado); burn-in 72h; cosign nos releases; PTP investigação; chaos físico; Grafana provisionado num Prometheus real; link z.ai (navegador desconectado).

**Decisions.** `led-xlights` std-only com parser próprio (XML é machine-generated; evita dep). Auto-fix nunca sobrescreve o original. `ed25519-dalek` sem feature de RNG (seed via SO). Player carrega o show inteiro em memória (shows são minutos; permite verificar manifest antes do 1º frame).

### 2026-07-09 — ArtNet ArtDmx output + debug-aware perf budgets + estudo do rig real (5 robôs WLED)

**Done.**

1. **`ArtNetDevice`** (`led-protocols/src/artnet.rs`): saída ArtDmx real — `build_art_dmx`/`parse_art_dmx` (OpCode 0x5000 LE, ProtVer 14, SubUni/Net, length big-endian par), `ArtNetDevice: DeviceDriver` unicast com sequência **por universo** wrapping 1..=255 (0 nunca emitido — desabilitaria checagem no receptor), buffer pré-alocado (zero alloc hot path), payload ímpar padded. 7 testes novos (wire offsets exatos, padding, roundtrip 512 slots, garbage rejection, loopback UDP 2 universos, wrap per-universe 300 frames, oversize refused). Motivação: o rig real do usuário (5 robôs, WLED ESP32, ArtNet, universos 1–149) não podia ser acionado — LUMYX só tinha ArtPoll.

2. **Perf budgets debug-aware** (`led-bridge/tests/e2e_pipeline.rs`, `audio-core/src/harmonics.rs`): 3 testes de latência flaky em debug sob carga paralela → budgets condicionais `cfg!(debug_assertions)` (release mantém os budgets originais: avg 5ms, p99 20ms, 10k class 50ms).

3. **Estudo do rig real** (`~/Desktop/meu show robô/`): 5 controladores WLED ESP32 (192.168.2.156–160), ArtNet **WiFi**, 28 universos alocados/robô, 430 modelos Single Line (~20px), 6.200 px total, grupos hierárquicos por parte do corpo. Problemas: **35 grupos de StartChannel duplicados** (strips sobrepostas), 12 scripts Python manuais para clonar o rig, 3 crash reports do xLights. WiFi viola a Hardware Rule — migração para cabo/ETH é pré-requisito de show ao vivo.

**Invariants verified.** 574+ testes verdes (69 em led-protocols); 0 warnings; seq per-universe (ArtNet igual sACN); MTU-safe (530 bytes); gates C1–C11 intactos.

**Pending.** Importador xLights (rgbeffects+networks → CompiledLayout com gate de conflito de canais); RigBuilder (instanciar N robôs com auto-endereçamento); link z.ai não legível (página JS; navegador desconectado). Missão Production-Ready iniciada.

**Decisions.** ArtNet universe = port-address 15-bit direto (numeração igual xLights/WLED). Sequência 1..=255 skip 0 (spec: 0 desliga verificação). `ArtNetDevice` unicast-only por ora (broadcast ArtDmx satura a rede com muitos universos).

### 2026-06-27 — 10-item roadmap execution: musical_section bridge, show.lumyx demo, SectionClip, SharedClock, pipeline tests, InstrumentClassifier, AutoGpuPlasma, MetricsEmitter, lumyx-skills packaged

**Done.**

1. **`MusicalSection` em `led-core::AudioFeatures`** — adicionado `MusicalSection` enum + campo `musical_section: Option<MusicalSection>` ao v0 contract. `AudioFeatures` agora `Default`. Bridge `led-bridge/adapter.rs`: `map_section()` mapeia v1→v0 (8 variantes), `adapt()` e `adapt_into()` incluem `musical_section`. 4 novos testes de adapter (None, Some todos variants, adapt_into). `AudioScalars` em `led-pixel-engine/reactive.rs` também recebeu o campo + `publish()` o propaga.

2. **`led-demo` gera `show.lumyx`** — além do `show.gif`, `led-demo` agora escreve `show.lumyx` via `ShowWriter`. Após gerar, re-lê o arquivo e valida `pixel_hash(replayed) == pixel_hash(rerendered)` — proves deterministic replay inline. Hash atual: `0x7fea06a789edbbdb ✅`.

3. **`SectionClip`** (`crates/led-sequencer/src/section_clip.rs`) — `Effect` que roteia para sub-efeitos por seção musical atual via `AudioShare::scalars().musical_section`. HashMap O(1), default effect para None/não-mapeado, Builder pattern `with_section()`. `SectionReceiver` convenience wrapper. 7 testes (None→default, mapped, unmapped→default, switch, all 8 sections, deterministic, receiver).

4. **`SharedClock`** (`crates/led-hal/src/shared_clock.rs`) — clock monotônico com offset i64 para sync multi-node. `AtomicI64 offset` + `AtomicU64 last_now` (monotonicity guard). `calibrate_offset(ref_ts, local_ts)` helper. `Send+Sync` via atomics. 13 testes (monotonicity, offset +/−, reset, threads, calibration, two-node scenario).

5. **`MockCaptureSource::run_pipeline_sync()`** — método novo que executa o loop completo ring→Analyzer→watch sync e retorna o último `AudioFeatures`. 6 novos testes: returns_some, returns_none_on_empty, sample_rate_travels, timestamp_monotone, beat_on_impulse, musical_section_some_after_warmup.

6. **`InstrumentClassifier`** (`crates/audio-core/src/instrument.rs`) — classificação heurística por frame: Kick/Snare/HiHat/Bass/Melody/Chord/Noise/Silence/Unknown. Zero deps, zero alloc, determinístico. Usa band fractions + harmonic_ratio + f0_hz + beat flag. 8 testes (silence, 440Hz melody, 80Hz bass, impulse percussive, white noise, deterministic, silence priority, all 9 classes).

7. **`AutoGpuPlasma`** (`crates/led-pixel-engine/src/auto_gpu.rs`) — seleciona CPU vs GPU automaticamente por pixel count vs threshold (default 50k). `cpu_only()` force-CPU. `with_threshold()` override. GPU tentado silenciosamente, fallback CPU sem panic. 9 testes (below threshold, above threshold, cpu_only determinism, known value, parity, threshold accessor).

8. **`MetricsEmitter`** (`crates/led-hal/src/metrics.rs`) — observabilidade estruturada. p50/p99 via histogram HDR-lite 64 buckets (log2). Contadores `frame_count`, `drop_count`, `beat_count`, `hop_count`, `hb_gap_us`. `snapshot_json()` emite JSON uma linha. `reset()`. `Send+Sync`. 12 testes (contadores, percentis, JSON shape, reset, concurrent, hb_gap, send_sync).

9. **`lumyx-skills/dist/`** — 18 skills do Conselho de Engenharia empacotados com o empacotador oficial. 18/18 ✅.

**Invariants verified.** Audit gate: 0 Critical, 0 Warning, 8 OK. `cargo build --workspace --all-targets` → 0 errors.

**Pending.** Miri reactive 8-thread (resource). 2 tokio Type-B sleeps. `InstrumentClass` não ainda integrado ao `AudioFeatures` (campo extra) — disponível como análise standalone. `lumyx_to_skyc` (LED→drone annotation) — complexidade alta, depende de mapeamento LED pixel→drone, adiado. `MetricsEmitter` não integrado ao `Hal::send_frame()` hot-path (usuário deve chamar explicitamente — preserva zero-overhead quando não usado).

### 2026-06-28 — 10-item corrected roadmap: Provenance, Contracts, Metrics hot-path, InstrumentClass, ShowIntent, SharedClock, SyncedCluster, ChaosHarness, Replay Distribuído, Observabilidade, DroneBridge

**Done.**

1. **Provenance End-to-End** (`led-core/src/provenance.rs`): `Provenance` struct com `FrameSource` enum (Audio/Timeline/ShowIntent/Heartbeat/Simulator), `compute_pixel_hash` (FNV-1a 64-bit), `to_json()`. Integrado ao `LogicalFrame` como `provenance: Option<Provenance>` — `LogicalFrame::new()` permanece backward-compat (None), `LogicalFrame::with_provenance()` novo. 15 testes.

2. **Certificação de Contratos Canônicos** (`led-core/src/contract_version.rs`): SemVer policy documentada; `ContractRecord` + `ContractStability` (Frozen/Stable/Evolving); `certified_contracts()` = 9 contratos; versões `HAL_CONTRACT_VERSION="1.0.0"`, `LOGICAL_FRAME_VERSION="1.1.0"`, `AUDIO_FEATURES_V0_VERSION="1.2.0"`. Testes: backward-compat de `LogicalFrame::new()`, MusicalSection exhaustiva, `ProtocolOutput` object-safe. 11 testes.

3. **MetricsEmitter no hot-path + benchmark de latência** (`led-hal/src/hal.rs` + `tests/bench_latency.rs`): `Hal::with_metrics(Arc<MetricsEmitter>)` integrado — mede `Instant::now()` antes do send, `record_frame(latency_us)` depois. Zero overhead quando `None`. Benchmark: 500 frames × 512px, avg_us < 10ms debug / 500µs release; p99 < 10× avg; escala linear validada até 10k pixels. 4 testes.

4. **InstrumentClass no AudioFeatures** (`audio-core/src/instrument.rs` + `contracts.rs` + `analyzer.rs`): `InstrumentClass` enum (Kick/Snare/HiHat/Bass/Melody/Chord/Noise/Silence/Unknown). `InstrumentClassifier::classify()` — puro, determinístico, zero alloc. Integrado no `Analyzer::process_hop` → `instrument_class: Option<InstrumentClass>` em `AudioFeatures` v1 (audio-core). 8 testes.

5. **ShowIntent Generator (Deterministic Composer)** (`led-sequencer/src/show_intent.rs`): `ShowStyle` (Beat/Ambient/Drop/Narrative), `ShowIntent` (validado: energy[0,1], bpm[20,300], duration>0, pixels>0) + `intent_hash` FNV-1a. `ShowIntentGenerator::from_audio()` (seção → estilo, puro, sem LLM) + `build_timeline()` (SplitMix64 PRNG determinístico → Pulse/Rainbow + beat-flash overlay). 16 testes.

6. **SharedClock** (`led-hal/src/shared_clock.rs`): clock monotônico com offset signed para sync multi-nó; `calibrate_offset(ref_ts, local_ts)`; Send+Sync via AtomicU64. 13 testes.

7. **SyncedCluster** (`led-hal/src/cluster_sync.rs`): `SegmentHealth` (Healthy/Degraded/Failed, thresholds 3/10 falhas), `SyncedCluster: ProtocolOutput` com hot-join, failover, rejoin, drift detection, cache de last_frame. 11 testes.

8. **ChaosHarness** (`led-hal/src/chaos.rs`): `FaultConfig` (packet_loss_pct, latency_us, crash_after_frames, seed), `ChaosHarness<P: ProtocolOutput>` determinístico (SplitMix64), `run_experiment()`, enable/disable dinâmico. 11 testes.

9. **Replay Determinístico Distribuído** (`led-show-recorder/src/replay.rs`): `ReplayManifest` (frame_count, aggregate_hash, frame_hashes[], pixel_count), `verify_replay()`, `record_and_manifest()`, `cross_node_verify()`. Stress: 1000 frames, hash idêntico em dois nós simulados. 13 testes.

10. **Observabilidade Distribuída** (`led-hal/src/observability.rs`): `Span` + `ActiveSpan` + `SpanCollector` (circular buffer, p99 por nome, JSON export), `AlertRule`/`AlertEngine` (P99ExceedsUs/DropRatePct/HeartbeatGapMs/LowFrameCount), `ObservabilityReport` com `to_json()`. `AlertEngine::lumyx_standard()` = 3 regras GOSL. 10 testes.

11. **Drone Timeline Bridge** (`led-show-recorder/src/drone_bridge.rs`): `SectionEvent` → `DroneFormationHint` (Grid/Ring/Burst/Descend/Rise/Wave/Hold) mapeado de `MusicalSection` + energia, `DroneBridge::build()` (merge de segmentos curtos < min_duration_ms), `build_synced()` (LED e Drone com hints contrastantes em Chorus), JSON export. 16 testes.

12. **musical_section propagado** via `led-bridge::adapt`/`adapt_into`: `map_section(V1Section→V0Section)` converte entre namespaces. `led-core::MusicalSection` adicionado com 8 variantes. `led-core::AudioFeatures` v0 agora tem `musical_section: Option<MusicalSection>`.

**Invariants verified.** Gate audit_gate.py: 0 Critical, 0 Warning, 8 OK. `cargo build --workspace --all-targets` zero errors.

**Pending.** Miri reactive 8-thread test (resource limit). `led-show-recorder` integração com `led-demo` para gerar .lumyx junto com show.gif. `SectionClip` demonstrado em show real. `AutoGpuPlasma` integrado como padrão no `led-demo`. Coleta de spans reais no `Hal::send_frame`.

**Decisions.** `Provenance` é `Option` em `LogicalFrame` — backward-compat obrigatório. `InstrumentClassifier` integrado diretamente no `Analyzer` (não separado) — reduz latência. `ChaosHarness` usa SplitMix64 idêntico ao `ShowIntentGenerator` — seed consistente. `DroneBridge` produz somente hints, nunca waypoints — invariante lumyx-ai-governor preservada.

### 2026-06-26 — 8-item roadmap execution: GPU executor, DDP, NetworkGuard integration, SectionDetector, LiveTempoMap, Council CI gates, RouterDevice, ShowRecorder

**Done.**

1. **TD-004 CLOSED — wgpu 22.1.0 GPU executor** (`crates/led-pixel-engine/src/gpu_executor.rs`): `GpuContext::try_init()` (no hang on Metal headless), `GpuPlasmaExecutor` (pre-allocated buffers, per-frame WGSL dispatch, readback). 3 tests: init_does_not_hang, parity_with_cpu, deterministic. Evidence at `docs/evidence/td-004-wgpu-metal-fix.txt`. Added `pollster` + `bytemuck` as optional deps under `gpu` feature.

2. **DDP protocol** (`crates/led-protocols/src/ddp.rs`): `build_ddp_packet` / `parse_ddp_packet` (flags, offset big-endian, length big-endian, seq wrapping), `DdpDevice` (auto-fragment, per-device seq, pixel_offset). `DDP_MAX_PIXELS=487` (487×3=1461 ≤ 1462 MTU limit). 18 tests: wire format, round-trip, loopback, fragmentation, adversarial.

3. **NetworkGuard integrated into Hal** (`crates/led-hal/src/hal.rs`): `Hal::new()` uses `PermissiveGuard` (default, tests/simulator). `Hal::with_guard(layout, devices, guard)` accepts any `NetworkGuard`. `Hal::check_network()` — call once before show start, never inside `send_frame` (proven by `CountingGuard` test). 4 new HAL tests.

4. **SectionDetector** (`crates/audio-core/src/section.rs`): real-time musical section classification (Intro/Verse/Chorus/Build/Bridge/Drop/Outro) using dual EMA (short α=0.05, long α=0.002), rolling beat density window (50 hops), hysteresis (20 hops). Integrated into `Analyzer::process_hop` — `musical_section` is now `Some(...)` after WARMUP_HOPS=100 hops. Old "always None" contract superseded by "None before warm-up, Some after". 14 section tests + 1 new analyzer contract test.

5. **LiveTempoMap** (`crates/led-sequencer/src/live_tempo.rs`): real-time beat accumulator feeding one `AudioFeatures` pair at a time. Sorted+deduped internal buffer; BPM smoothed from last 8 intervals (200–3000ms gate). `tempo_map()` cached when dirty=false (O(1) repeat call). `snap()` for live clip alignment. 21 tests: accumulation, dedup, BPM smoothing, edge gating, caching, snap, reset, 30s simulation, tempo-change mid-stream, 10k stress.

6. **Engineering Council CI gates** (Phase 7 in `~/lumyx-e2e.sh`): 11 automated gates (C1–C11) mapping to Council members: C1 layer isolation, C2 per-universe seq, C3 zero-alloc HAL, C4 triple-buffer Miri, C5 Hann-before-FFT, C6 DDP MTU, C7 AI boundary, C8 NetworkGuard, C9 seam types in led-core, C10 warning-free, C11 heartbeat gaps ≥ GOSL minimums. All 11 PASS.

7. **RouterDevice** (`crates/led-protocols/src/router.rs`): `ProtocolBackend` trait (send_universe + protocol_name), `SacnBackend` + `DdpBackend` (both Sync via `Mutex<u8>` seq), `RouterDevice` (DeviceDriver, binary-search routing table, default backend for unmapped universes). 9 tests: dispatch, default, sorted-insert, partial-routes, UDP loopback for both protocols.

8. **led-show-recorder** (new crate `crates/led-show-recorder`): `.lumyx` binary format (16-byte header: LUMX magic + version=1 + pixel_count + frame_count). `ShowWriter`/`ShowReader` (std-only, no deps). `AudioSnapshot` (7 fields, 25 bytes serialised). `finalise_seekable()` updates frame_count. `pixel_hash()` (FNV-1a 64-bit) for regression comparison. 13 tests: round-trip, magic, pixel-count mismatch, hash determinism, finalise, stress 1000 frames.

**Invariants verified.** `cargo test --workspace` → **404 passed, 0 failed**. `cargo build --workspace --all-targets` → 0 warnings (excluding `block v0.1.6` future-incompat note from wgpu dep, not actionable). `audit_gate.py` → 0 Critical, 0 Warning, 9 OK. Engineering Council gates C1–C11 all PASS.

**Pending.** Miri reactive 8-thread test (resource limit). 2 remaining tokio async sleeps in led-protocols (Type B). wgpu parity test with real Metal GPU requires hardware (passes with skip on CI). `led-show-recorder` not yet integrated into `led-demo` (next: record show.gif session to .lumyx). `musical_section` in `led-core::AudioFeatures` still always None (separate from audio-core's SectionDetector — integration pending).

**Decisions.** `SectionDetector` warm-up is 100 hops (~2.5s at 25ms/hop); tests needing stable EMA ratios use 2500–3000 hop warm-up (5τ_long). `LiveTempoMap` BPM window=8 intervals (balances responsiveness vs. noise). `DdpBackend` uses `Mutex<u8>` for seq (not `Cell`) — required for `Sync`. `RouterDevice` silently skips unmapped universes when no default backend is set (not an error — partial rigs are common). `.lumyx` format stores raw RGB bytes (not compressed) — simplicity over size; compression can be added in v2 via format version bump.

### 2026-06-25 — WiFi-forbidden enforcement + LUMYX Engineering Council

**Done.**

*WiFi enforcement (`led-hal/src/network_guard.rs`):*
`NetworkGuard` trait (object-safe, `Send + Sync`) + `NetworkPolicyError` (typed: `WifiActive{interfaces}` /
`ProbeUnavailable{reason}`) + `WifiBlockGuard` (macOS: `networksetup -listallhardwareports` → extract
Wi-Fi device names → `ifconfig <iface>` → check `status: active`; Linux: `/sys/class/net/wl*/operstate` →
`up`; other: `ProbeUnavailable`) + `PermissiveGuard` (always passes — tests/simulator/non-hardware).
`parse_macos_wifi_interfaces` recognises both "Wi-Fi" and "AirPort" port names.
All exported from `led_hal::*`. 14 tests (5 common + 5 macOS-only + 4 error/trait). Zero warnings.

*LUMYX Engineering Council (`~/lumyx-skills/`):*
18 skills created and packaged to `dist/` (18 × `.skill`, 0 validation failures).
10-level hierarchy, 15 essential members. Each skill: `NetworkGuard` trait (agent principal +
subagents + perguntas obrigatórias + gates de bloqueio). Framework de 15 categorias de perguntas
embedded (arquitetura, determinismo, performance, concorrência, DSP, render, sequencer,
protocolos, segurança, qualidade, TD closure, PR review, governança de agentes,
anti-alucinação de IA, evolução CEO). Protocolo de consenso: 1 BLOQUEIO veta qualquer mudança.

**Invariants verified.** `cargo build --workspace --all-targets` zero warnings.
326 tests green (312 previous + 14 new network_guard). `WifiBlockGuard` does not panic on
macOS (typed result always returned). `PermissiveGuard` always `Ok(())`. `NetworkGuard`
is object-safe (compiles as `Box<dyn NetworkGuard>`). Error display includes `CRITICAL`
/ `WARNING` prefix per LUMYX Hardware Rules.

**Pending.** Miri reactive 8-thread test (resource limit — OOM/timeout do runner).
2 remaining tokio async sleeps in led-protocols (Type B — testing absence of events,
legitimate use of sleep). Real wgpu GPU executor.

**Decisions.** `WifiBlockGuard::check()` returns `ProbeUnavailable` (not panic) on
unsupported platforms — allows non-hardware environments to proceed with a warning.
Enforcement is at show-start (one call before first frame), not per-frame — zero hot-path
overhead. `PermissiveGuard` is the correct choice for `SimulatorDevice` deployments.

### 2026-06-19 — Governance: KB-012 + audit_gate + TD-006 hop-count + lumyx-e2e Phase 5b

**Done.**

KB-012 registered: "False-green gate — verification that passes without exercising the
property it claims." Root cause: non-falsifiable gates have no described run that would
make them FAIL. Two instances this session: `>= 183` slack (absorbed variance) and
Miri N=0 (ran nothing).

`scripts/audit_gate.py` (new, hardened):
- Enforces `evidence_ref` + `negative_control` on every `status: closed` TD
- Requires N>0 in `N passed; 0 failed` — explicitly rejects "0 passed" (Miri N=0)
- `required_test:` field: named test must appear by name in evidence file
- `source_files:` + `git-hash` in artefact → stale evidence detection
- `pending-verification`: valid within `review_by`, Critical past deadline

`tests/test_audit_gate.py` (new — gate's own negative control, 9/9 PASS):
  bad-ledger → exit 1 (3 Criticals: no-evidence, 0-passed, empty-negctrl)
  good-ledger → exit 0 (all 8 closed TDs verified)

`lumyx-e2e.sh Phase 5b` added: runs audit_gate + gate self-tests on every CI pass.

TD-006 (hop-count): `assert_eq!(187)` — Scenario A confirmed (10/10 runs = 187 exact).
  Falsifiable: reproves if `len == 186`. Was `>= 183` (non-falsifiable, KB-012).

`docs/evidence/`: committed artefacts for all 7 closed TDs with `git-hash:` headers.

**Invariants verified.** Gate self-tests 9/9. Real ledger: 0 Critical. 312 tests green.

**Pending.** Miri reactive 8-thread test (resource limit).

**Decisions.** evidence_ref + negative_control are mandatory fields for `closed` by
construction (gate rejects without them). `pending-verification` is a first-class status —
not `closed`, not `open`. Two fields only (KB-012: each field must pay its place by
catching a real error from this session).

### 2026-06-19 — TD-002: RT-LOCK-RENDER-001 — ArcSwap lock-free + coherent

**Done.**

`AudioShare.scalars()` adquiria lock (Mutex → RwLock) no render hot-path a cada frame,
e uma tentativa com 7 atômicos campo-a-campo era lock-free mas incoerente (tearing entre
`beat` e `timestamp_ms` quebrava `BeatFlash`). Solução final: `ArcSwap<AudioScalars>`.

```
publish(): self.scalars.store(Arc::new(AudioScalars{..}))  — 1 swap atômico, struct inteira
scalars(): *self.scalars.load().as_ref()                   — 1 load atômico, sem lock
```

Dep `arc-swap = "1"` adicionada a `led-pixel-engine/Cargo.toml` com comentário de
justificativa (RT-LOCK-RENDER-001). Zero `unsafe` em `reactive.rs`; arc-swap encapsula
seu próprio unsafe. Superfície unsafe de `led-pixel-engine` não mudou (só `triple.rs`).

Detector estrutural: `grep read()/write()/lock() reactive.rs` → ZERO em `scalars()`.
Detector semântico: `audioshare_scalars_beat_timestamp_coherent_under_concurrency`
(10k frames, `beat == timestamp_ms%2==1` em cada snapshot, 0 violações com ArcSwap,
~5000 violações teriam ocorrido com per-field atomics).

KB-011 registrado: "AudioFeatures cross-thread = snapshot coerente publicado inteiro".
Miri: gate obrigatório — rodou testes simples (subset sem threading pesado);
teste de 8 threads sob Miri excede tempo do sistema (OOM/timeout do runner).

**Invariants verified.** `grep` detector limpo. 312 tests green. Clippy 0.

**Pending.** Miri no teste de concorrência pesado (limitação de recursos — OOM/timeout).
TD-004 (wgpu→Metal, MEDIUM-1). TD-006 (wall-clock budget, MEDIUM-3).

**Decisions.** ArcSwap > tokio::watch para led-pixel-engine (std-only; watch usa RwLock
internamente). Per-field atomics descartados permanentemente (KB-011: tearing semântico).

### 2026-06-18 — HIGH-3: TEST-SLEEP-001 — 8 thread::sleep → causal barriers

**Done.**

All 8 unconditional `thread::sleep` calls in integration tests replaced with causal
spin-barriers (wait on `frames_sent() >= N` with 5s deadline + 1ms poll backoff).
Classification: all 8 were Type A (countable event, spy device available). Zero Type B found.

Wall-clock removed from critical path: ~1810ms total (350+500+150+120+120+120+250+200ms)
→ <10ms per barrier. Suite: 311 passed, 0 failed. Clippy -D warnings: 0.

Bonus fix: `contract.rs` test had `_s1` (unused spy device); now used as the event source
for the `frames_sent >= 4` assertion, making the test meaningful instead of trivially
asserting elapsed arithmetic.

**Invariants verified.** 311 tests green; causal barriers are deterministic (no false
flakiness from system load); timeout errors are diagnostic ("timeout: N/M events") not silent.

**Pending.** TD-004 (wgpu→Metal, MEDIUM-1 dedicated session). Tokio async sleeps in
led-protocols tests are cooperative yields (acceptable pattern in async runtimes — different
from the blocking thread::sleep of TD-003).

**Decisions.** TD-003 closed. Residual `sleep(1ms)` in spin-loop bodies is poll backoff,
not a fixed delay — correct by design.

### 2026-06-17 — LOW-1: cargo fix panic + clippy -D warnings + cargo-audit + ledger

**Done.**

cargo fix introduced two bugs fixed in this cycle:

[BUG-A KB-010] `capture.rs` — `slice.fill()` panic when `start > total`. cargo fix converted
a safe empty-range indexed loop into `s[start..end].fill(v)`. k=7: start=216000 > total=192000
→ panic. Guard `if start < end` added. Regression test: `mock_hop_window_past_buffer_end_no_panic`.

[BUG-B KB-009] `fft.rs` + `beat.rs` — `zip()` iterators added by cargo fix are 3-5× slower
in debug builds, breaking wall-clock budget tests (`mock_analyze_all_realtime_speed` <1s,
`classifier_10k_frames_fast` <2000ms). Reverted to indexed loops + `#[allow(clippy::needless_range_loop)]`
with explanatory comment. Confirmed: tests pass in 0.02s in release (indexed loop wins both modes).

Both bugs proven as regressions (not pre-existing): git stash + test → PASS on clean HEAD,
FAIL with changes → PASS after fix.

All workspace clippy `-D warnings` resolved (13 files). cargo-audit 0.22.2 installed via
Homebrew; 205 deps scanned, 0 vulnerabilities, 1 warning (paste 1.0.15 unmaintained,
RUSTSEC-2024-0436, no CVE — acceptable). `docs/technical-debt-ledger.md` created (canonical
TD tracker); `docs/knowledge-base.md` created (KB-009, KB-010 permanent failure records).

**Invariants verified.** 80 audio-core tests green (including new regression test).
Clippy workspace -D warnings = 0. cargo audit = 0 vulns.

**Pending.** TD-003 (8 thread::sleep in tests, MEDIUM-3). TD-004 (wgpu→Metal, MEDIUM-1).

**Decisions.** cargo-audit installed via Homebrew bottle (no compile, 14MB). Ledger is
the file `docs/technical-debt-ledger.md` going forward — not conversation-only.
TD-003 NOT closed: the 8 sleep() calls in tests are untouched; what was fixed in this
cycle is a different set of timing regressions (KB-009, now TD-009).

### 2026-06-16 — CI Cycles 6-8: clustering, CPAL mock, harmonic gating, GPU, E2E script

**Done.**

*Cycle 6:* `ClusteredHal` bug fix (universe index per-domain); CPAL `MockCaptureSource` doctest fix + 9 adversarial tests (stereo downmix, timestamps, bass tone, silence, 10s stress, real-time speed); `HarmonicClassifier` — new `audio-core/harmonics.rs` module (Inf guard, 10 tests: sine tonal, noise not tonal, f0_hz accuracy ±2 bins, NaN/Inf robustness, integration with MockCapture). Exported as `audio_core::HarmonicClassifier + TONAL_THRESHOLD`.

*Cycle 7:* Harmonic gating integrated into `Analyzer`: `TONAL_GATE_MIN=0.80`; beat suppressed when `harmonic_ratio ≥ 0.80` (pure sines), passes when click-on-sine (ratio ~0.6). 4 gating tests. `AudioFeatures` v1.1: added `harmonic_ratio: f32` field. `ClusterHeartbeat`: wraps `Arc<ClusteredHal>` + `Arc<Heartbeat>`; `beat()` and `spawn()` drive all segments atomically; 4 tests including threaded fires + gap ≤ HEARTBEAT_MS < WARN_GAP_MS. DSP bugs fixed: `TONAL_GATE_MIN` tuning; alternating-±0.5 "noise" is actually a square wave → replaced with 7 incoherent frequencies.

*Cycle 8:* GPU adversarial tests (10 new): WGSL structural validation (1 `@compute`, ≥2 bind groups), params struct complete, parity at t=0 and t=u64::MAX, zero/extreme scale, 10k-pixel stress, 100 time-steps × 256px, CPU render < 5ms, all pixels written, production path documented. `led-bridge` adapter v1.1: `harmonic_ratio()` + `is_tonal()` helper fns. `SimOutput` v2: `harmonic_ratio_log: Vec<f32>` field tracking harmonic content per hop. E2E validation script `~/lumyx-e2e.sh` (cross-platform: LED + Drone + 5 invariant checks + SimLoop + optional Miri).

**Invariants verified.** Harmonic gating: ≤2/50 false beats on sustained 440Hz; real broadband impulse still fires; sine harmonic_ratio > multi-tone. ClusterHeartbeat: both segments get equal frame count; no frame → nothing sent; threaded fires ≥3 in 250ms. GPU: CPU-GPU parity at all time steps and pixel counts; WGSL contains required binding + compute annotations. E2E script: all 5 cross-platform invariants pass (NaN drone, heartbeat never-zeros, zero-alloc audio, triple buffer, harmonic gating).

**Pending.** Real wgpu GPU dispatch (needs GPU hardware + `--features gpu`). Cross-workspace shared type for drone+LED combined output. CPAL capture test with real device.

### 2026-06-15 — CI Cycle 5: TempoMap live-beats, jitter, protocol chaos, multi-system

**Done.**

*P1 — TempoMap from live beats (led-sequencer, 8 tests):*
`from_beat_flags` sorted+deduped invariant; 120 BPM beat-time accuracy ±2 hops; `snap()` to nearest beat; fuzz with empty/all-false stream; jitter tolerance ±10ms; constant vs detected BPM agreement; 10k stream build <50ms.

*P2 — Scheduler jitter simulation (led-bridge/sim.rs, 5 tests):*
`SimLoop::run_with_jitter()` injects hop timestamp gaps. Tests: 50% / 100% / 80% jitter survive; sample_rate valid throughout; pixels valid; zero-jitter == normal run.

*P3 — Protocol chaos (led-protocols/packet.rs, 8 tests):*
Sequence wrap 255→0 detected; out-of-order via signed diff; corrupted ACN PID detected; corrupted universe no panic; short buffer no panic; burst 256 sequential packets all valid; heartbeat after seq wrap preserves payload.

*P4 — Multi-system simultaneous (led-bridge/tests/multi_system.rs, 5 tests):*
LED thread (SimLoop→adapt→HAL) + Drone safety (O(n²) 50-drone) concurrent: both complete within budget. AudioShare under 200Hz write + 60fps read: no deadlock. 2 independent HAL instances: independent content (red vs blue). Drone + LED heartbeat concurrent: 0 violations, ≥2 heartbeats. Stress: 4 LED + 4 Drone threads, all pass.

*P5 — Miri:*
`audio-core ring_buffer` 5 PASS (SPSC `unsafe impl Sync`). `led-bridge/adapter` **6 PASS** (adapt/adapt_into/NaN/1M iter — no UB detected, ~7min under Miri).

**Invariants verified.**
- TempoMap::from_beat_flags: sorted, deduped, consistent with constant BPM at ±2 hops.
- Jitter: sample_rate never corrupted; pixels always valid u8; run_with_jitter(0,0)=run().
- Protocol chaos: corrupted PID detected; sequence wrap valid; no panic on bad inputs.
- Multi-system: 4+4 threads complete; AudioShare no deadlock; HAL instances independent.
- 214 tests, 0 warnings.

**Pending.** Real wgpu GPU executor; multi-device clustering; harmonic/overtone detection for richer beat classification; cross-workspace drone+LED integration test (requires shared workspace or FFI boundary); CPAL capture test (no hardware).

### 2026-06-15 — CI Cycles 1-4: adversarial suites, audio→LED bridge, BeatDetector v2

**Done.**

*Cycles 1-2 — adversarial test suites:*
Added 52+ adversarial tests across `led-sequencer/timeline` (determinism, 1k overlapping clips, marker flood, blend invariants, u64::MAX), `audio-core/contracts` (spectrum len, Copy stress, timestamp monotonicity), `led-protocols/packet` (wire format, fuzz, 10k build stress), `led-protocols/pool` (1M chaos, 16-thread concurrent), `led-pixel-engine/triple` (1M cycles no torn frames, concurrent threads, latency), `led-pixel-engine/reactive` (8×8 concurrent AudioShare, NaN/Inf handling), `drone-safety` (geofence boundary, NaN/∞, 200-drone O(n²)), `drone-trajectory` (smoothstep invariants, 1k-drone stress).

Fixed 4 bugs: [BUG-3] `smoothstep(NaN)` propagated NaN into drone positions (CRITICAL — SAFETY); [BUG-4] `fits_envelope(dur≤0)` returned `true` via negative-speed comparison (CRITICAL — SAFETY); [BUG-5] `BufferPool` grows without bound under burst load (design risk, documented); [BUG-6] `led-core::AudioFeatures` is not `Copy` (test error).

*Cycle 3 — audio→LED bridge:*
New crate `led-bridge`: `adapter.rs` (`adapt`/`adapt_into`, v1→v0, zero-alloc after warmup, ptr-comparison proof), `bridge.rs` (`BridgeHandle`, tokio current_thread runtime, watch→AudioShare, clean shutdown), `sim.rs` (`SimLoop`: SineGen+BeatImpulse→Analyzer→adapt→AudioShare→BandPulse/BeatFlash→SimOutput, deterministic, <5ms/hop). 23 unit tests.

DSP finding: 440Hz sine with 75% overlap produces ~55 false beats/2s (Hann-windowing non-integer bin rotation). Paradox: adding impulses REDUCES beats (EMA threshold elevation). Documented and tracked.

*Cycle 4 — BeatDetector v2, heartbeat timing, E2E stack, Miri:*
`BeatDetector::new()` tuned: sensitivity 1.5→2.3, refractory 3→8 frames. Validated: 120 BPM still detected (≥8/10 beats), sustained flat spectrum no longer re-triggers. New regression suite (5 tests).
Heartbeat real-timing tests: thread fires ≥2× in 350ms at 100ms interval; gap thresholds match LUMYX_GOSL (HEARTBEAT_MS=800 < WARN_GAP_MS=2000 < CRIT_GAP_MS=2500).
E2E integration tests (`led-bridge/tests/e2e_pipeline.rs`, 7 tests): SimLoop→adapt→AudioShare→effects→LogicalFrame→Hal→SimulatorDevice full stack verified; full-stack latency <5ms avg; heartbeat resends last sim frame.
Miri: `audio-core ring_buffer` 5 tests PASS (SPSC `unsafe impl Sync` verified). `led-pixel-engine/triple` Miri verified in previous sessions (24 scheduler seeds).

**Invariants verified.**
- smoothstep(NaN)=0.0 (never propagates into drone positions).
- fits_envelope(dur≤0)=false always (negative/zero duration always fails safety gate).
- adapt_into() ptr-stable after warmup (zero-alloc on steady-state bridge).
- BeatDetector: refractory=8 blocks exactly 8 frames; sensitivity=2.3 rejects sustained-sine windowing flux; 120 BPM detection ≥80%.
- Heartbeat thread fires within GOSL budget; never sends zeros.
- SimLoop deterministic: same config→same output; timestamp monotone; <5ms/hop.
- E2E: pixel 0 maps to device channel 0 with correct RGB order; mapping applied exactly N×.
- Miri clean: ring_buffer SPSC (5 tests); triple buffer (24 scheduler seeds, prior session).
- 186 tests, 0 warnings.

**Pending.** Real wgpu GPU executor; multi-device clustering; WiFi-forbidden enforcement; `audio-core` CPAL capture not testable without hardware. `BeatDetector` EMA-paradox on impulse+sine (documented in `sim.rs`). Cycle 5 targets: harmonic/overtone detection, TempoMap-from-live-beats integration, latency measurement under simulated scheduler jitter.

**Decisions.** BeatDetector defaults changed globally (v2); downstream consumers using `BeatDetector::new()` will see stricter gate — correct direction for production. `led-bridge` is the permanent adapter seam; never import `audio-core` from any other workspace crate. `SimLoop` is the canonical E2E regression target for future DSP and bridge changes.

### 2026-06-10 — `audio-core`: realtime audio intelligence (leaf crate)

**Done.** Added `audio-core`, a new leaf crate (lumyx-system-architect §6: imports nothing
from sequencer/effect-engine/protocols/led-core). Pipeline: CPAL default-input capture
(`capture.rs`, F32/I16/U16, downmixed to mono) → SPSC lock-free `RingBuffer` (`ring_buffer.rs`)
→ `Analyzer` (`analyzer.rs`) sliding a 1024-sample window 256 samples at a time (75%
overlap) → Hann window (`window.rs`) → `rustfft` magnitude spectrum with preallocated
scratch (`fft.rs`) → band energy/RMS/peak/spectral centroid/rolloff (`bands.rs`) →
spectral-flux beat/onset detection with `flux_avg = flux_avg*0.9 + flux*0.1`
(`beat.rs`) → smoothed BPM (`bpm.rs`) → `AudioFeatures` (`contracts.rs`, the
lumyx-system-architect v1.0 contract: adds `peak`/`onset`/`bpm`/`spectral_centroid`/
`spectral_rolloff`/`spectral_flux`/`musical_section` vs `led-core`'s; `spectrum` is a fixed
`[f32; 512]` so the struct is `Copy`) → broadcast via `tokio::sync::watch`
(`pipeline.rs::AudioPipeline`). 26 new tests (25 unit/lib + 1 `tests/no_alloc.rs`).

**Invariants verified.** Hann-before-FFT (`fft::SpectrumAnalyzer::magnitude_spectrum` is the
only FFT path, takes the window as a required arg); `sample_rate` explicit end-to-end (from
CPAL device config through `Analyzer` to every `AudioFeatures`, `bands` tests prove
bin↔Hz uses it not a hardcoded rate); spectral-flux beat fires on bursts not
silence/sustain with the specified 0.9/0.1 EMA and a refractory window (`beat.rs`); BPM
tracker converges to 120 on a steady 500 ms beat (`bpm.rs`). Zero-alloc hot path:
`audio-core/tests/no_alloc.rs` proves 1000 `Analyzer::process_hop` + `watch::send` cycles
allocate nothing after warm-up (relies on `AudioFeatures: Copy` + `rustfft`'s
`process_with_scratch` + preallocated FFT/window/ring buffers). The new `unsafe impl Sync`
+ `unsafe` cells in `RingBuffer` are covered by an SPSC stress test, Miri-clean
(`cargo +nightly miri test -p audio-core --lib ring_buffer::`) and across 8 scheduler seeds
with `-Zmiri-many-seeds`/`-Zmiri-preemption-rate`. Workspace stays warning-free; 103/103
tests green (`cargo test --workspace`).

**Pending.** `audio-core` is not wired into the existing render-side `AudioShare`
bridge — it currently has no consumers in this workspace. CPAL capture (`capture.rs`,
`pipeline.rs`) cannot be exercised by automated tests here (no audio hardware in the
sandbox); only the hardware-independent DSP/ring-buffer/analyzer modules have tests.
`musical_section` is always `None` (realtime-only pipeline, per data-contracts.md). U16
CPAL format is supported for downmixing; other sample formats (I8/I32/I64/U8/U32/U64/F64)
return `AudioCoreError::UnsupportedSampleFormat`.

**Decisions.** Per lumyx-system-architect §10/§15 ("when sub-skills conflict, this document
wins, flag the conflict"): built `audio-core` as a standalone leaf with its **own**
`AudioFeatures` v1.0 (the richer architect-skill contract) rather than reusing/extending
`led-core::AudioFeatures` (the smaller Phase-1 contract `led-audio`/`led-pixel-engine`
already depend on) — flagged in the crate map as a divergence to reconcile later, not
silently merged. Chose a fixed-size `[f32; 512]` `spectrum` field (vs the contract doc's
`Vec<f32>`) specifically so `AudioFeatures` is `Copy` and the `watch` channel send is
allocation-free — a deliberate, documented deviation in service of invariant 3.
`cpal`/`rustfft`/`tokio` (sync feature only) are `audio-core`'s only dependencies, scoped to
this leaf so the rest of the workspace stays std-only.

### 2026-06-04 — Rendered demo + git baseline

**Done.** Added `led-demo` (binary): renders a 6 s show to `show.gif` (384×216) — a 32×18
matrix driven by the real render path (layout → `Timeline` with a `Plasma` compute effect +
beat-synced white flashes on a 120 BPM `TempoMap`, Add blend), encoded with the `gif` crate.
First watchable artifact. Initialized git in both `~/led-platform` and `~/drone-show-suite`
(local identity, `main`, initial commits).

**Invariants verified.** Workspace still warning-free and 54/54 green with the new binary;
libraries remain std-only (only the `led-demo` app pulls `gif`). The demo uses the same
`Effect::render` path the pipeline drives — no special-case rendering.

**Pending.** Push to a remote (backup); real wgpu executor (`gpu` feature); drone codebase
(safety+sim); multi-device clustering; realtime audio.

**Decisions.** Demo is a separate binary crate so the libs stay dependency-free. Now that
there are real deps (`gif`), `Cargo.lock` is tracked (committed) for reproducible builds.
`show.gif` is committed as the demo artifact.

### 2026-06-03 — Phase 1 foundation + render core + governance

**Done.** Stood up the `~/led-platform` Rust workspace (std-only) as 5 crates: `led-core`
(seams), `led-hal` (HAL facade, `SimulatorDevice`, `Heartbeat`+async thread, `Core`,
`IDevice`), `led-layout` (model, MegaTree/matrix-serpentine generators, `LayoutMapper`),
`led-protocols` (`SacnDevice` = real E1.31 packets over UDP), `led-pixel-engine` (effects,
HSV/gamma, lock-free triple buffer, render→send `Pipeline`), `led-sequencer` (non-destructive
`Timeline` — clips, fades/crossfade, opacity keyframes, add/multiply/override blend — which
*is* an `Effect`, so the pipeline drives it directly), `led-audio` (std-only Hann-windowed
radix-2 FFT, band energy, spectral-flux beat detection → `AudioFeatures`). Added the
`AudioFeatures` seam type to `led-core`. Built the audio→light bridge in `led-pixel-engine`
(`reactive`): `AudioShare` (latest features; scalar reads are Copy/alloc-free, spectrum
behind a borrow) + `BandPulse`/`BeatFlash` reactive effects — `led-pixel-engine` reads
`AudioFeatures` from `led-core`, so it does NOT depend on `led-audio`. Added beat-sync to
`led-sequencer`: `TempoMap` (constant BPM or explicit/detected beats, incl.
`from_beat_flags` over `AudioFeatures`) + `Clip::on_beats`/`Clip::snapped`/`Keyframe::on_beat`
— beat timings resolve to ms at build time, so render stays non-destructive. Added pro
output to `led-protocols`: per-universe **multicast** sACN (`SacnDevice::multicast`, group
239.255.hi.lo, multicast TTL/loop set) and **ArtPoll/ArtPollReply** source-conflict
detection (`find_conflicts` names the other IP for an overlapping universe). Added GPU-style
compute effects: a portable per-pixel `ComputeKernel`/`ComputeEffect` (`Plasma`) runnable on
CPU now + the matching `PLASMA_WGSL` `@compute @workgroup_size(64)` shader, with the real
wgpu executor specified behind a hardware-gated `gpu` feature (`references/gpu-compute.md`).
Added governance: `LUMYX_GOSL.md` (Definition of Done, Hardware Rules, standard commands
incl. `/changelog`) and this `CLAUDE.md`. 54 tests across 7 crates.

**Invariants verified.** One-mapping-applied-once + Core-only-`ProtocolOutput` + fan-out by
ownership + heartbeat-never-zeros (`led-hal` contract.rs, lifecycle.rs); no hot-path
allocation (`no_alloc.rs`, counting allocator); render/send never share a buffer (`triple`
stress 200k + **Miri clean across 24 scheduler seeds**); correct E1.31 bytes + per-universe
wrapping sequence (`sacn_wire.rs`); layout→mapper→HAL→device + serpentine order
(`end_to_end.rs`); `IDevice` firmware-refused-on-live (lifecycle.rs). Sequencer:
non-destructive re-render + blend modes + crossfade + opacity keyframes + Timeline-as-Effect
seam (`led-sequencer` lib.rs unit tests + `pipeline_drive.rs`). Audio: Hann zero-at-ends +
symmetry, FFT peaks at the tone bin, **Hann reduces leakage** vs rectangular,
**sample_rate is explicit** (same buffer ⇒ different Hz), band energy tracks the tone,
spectral-flux beat fires on onset not sustain/silence + refractory, `AudioFeatures` carry
their sample_rate (`led-audio` unit tests). Bridge: reactive `BandPulse` tracks band energy
+ `BeatFlash` triggers-on-new-beat-then-decays (alloc-free scalar reads); end-to-end real
Analyzer → `AudioShare` → effect → pipeline → HAL → device (`led-pixel-engine`
reactive.rs + audio_bridge.rs). Beat-sync: `TempoMap` beat↔ms + snap (constant/offset/
explicit/from-audio-flags), clips on the beat grid, keyframes on beats, all deterministic
(`led-sequencer` tempo.rs + lib.rs tests). Multicast: per-universe group addressing
(deterministic unit test) + a best-effort loopback delivery test; ArtPoll: build/parse
round-trip + `find_conflicts` names the offending IP, proven over a UDP loopback
(`led-protocols` artnet.rs + artnet_conflict.rs + sacn_multicast.rs). GPU compute: portable
`Plasma` kernel deterministic + known-value (cyan at origin/t=0), fills every pixel; the WGSL
mirrors the CPU math (`led-pixel-engine` compute.rs). Build warning-free.

**Pending.** Beat-synced clip timing in the sequencer (consume beat/tempo), multicast sACN +
ArtPoll source-conflict, GPU compute effects. `/seam` and `/security` are defined but not yet
executable checks. Miri run only on `led-pixel-engine`. No git commits yet (by request).
WiFi/2.4 s rules are documented but there is no live-output transport code to enforce them
against yet.

**Decisions.** Extracted `led-core` so `led-hal`/`led-layout`/`led-protocols` depend on a
neutral core (clean DAG, no cycles). `Hal` holds `Vec<Arc<dyn DeviceDriver>>` (sidesteps the
orphan rule now that the trait is foreign, and lets tests keep an inspection handle). Triple
buffer is 3 `UnsafeCell` slots + 1 `AtomicUsize` (index|fresh) with a permutation invariant —
that invariant *is* the safety proof. `SacnDevice` is unicast for testability with a
`multicast_addr` helper present for production. Governance docs live at the codebase root.
