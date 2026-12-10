# ADR-0005 — WiFi proibido para shows ao vivo

- **Status:** aceito
- **Data original:** 2026-06-03 (regra no `LUMYX_GOSL.md` desde a fundação);
  enforcement em código 2026-06-25 (`NetworkGuard`)
- **Fonte:** LUMYX_GOSL.md Hardware Rules; CLAUDE.md changelog 2026-06-25

## Contexto e problema
Saída de LED em tempo real precisa de timing estável — controladores WLED/FPP
entram em modo de segurança após ~2,5 s de silêncio, e frames atrasados causam
flicker visível. WiFi introduz **jitter de 5–50 ms** e perdas esporádicas que
são fatais para saída ao vivo. O rig atual do usuário está, ironicamente, todo
em WiFi — o que torna a regra concreta, não teórica.

## Decisão
**WiFi é proibido para output ao vivo.** A saída roda em Ethernet cabeada (ou
DMX/SPI com fio). WiFi pode existir só para config/monitoramento, e a UI deve
tornar a limitação explícita — nunca tratá-la como bug.
- Enforcement: `NetworkGuard` (`led-hal`) — `WifiBlockGuard` sonda a plataforma
  (macOS `networksetup`+`ifconfig`; Linux `/sys/class/net/wl*/operstate`) e
  recusa iniciar o show se uma interface WiFi estiver ativa. `PermissiveGuard`
  para simulador/testes.
- A checagem é no **start do show** (uma chamada antes do 1º frame), nunca no
  hot-path — zero overhead por frame (provado por `CountingGuard`).

## Consequências
**Boas:** a plataforma se recusa a iniciar num setup que vai falhar ao vivo —
o operador descobre no ensaio, não no palco. Erro tipado com prefixo
CRITICAL/WARNING conforme as Hardware Rules. Reforça o ADR-0003 (DDP + fio como
caminho de capacidade).
**Ruins/custos:** o rig atual precisa migrar de WiFi para Ethernet
(ESP32-POE/QuinLED) antes de qualquer show ao vivo — custo de hardware real para
o usuário. `WifiBlockGuard` retorna `ProbeUnavailable` (não-fatal) em
plataformas não suportadas, permitindo ambientes não-hardware prosseguirem com
aviso.

## Alternativas rejeitadas
- **Permitir WiFi com buffer maior** — buffer esconde jitter às custas de
  latência; para show sincronizado com música, latência variável é tão ruim
  quanto perda.
- **Só documentar, sem enforcement** — o rig do próprio usuário prova que a
  documentação sozinha não impede o erro; o guard torna a regra executável.
- **Detecção de jitter em runtime** — reativo demais; a falha já aconteceu no
  palco. O guard é preventivo, no start.

## Emenda 1 (2026-12-04) — o enforcement passa para o **ponto de efeito**, por tipo (TD-040)

**Estado:** aprovada pelo proprietário em 2026-12-05 (ramo `fix/td-040-saida-autorizada`; accept v4 adenda 1, `~/lumyx-evidence/2026-12-04-td040/accept-v4-adenda-1.md`, sha256 `2c7fc831…6c54`).
Accept v2 do TD-040 (`~/lumyx-evidence/2026-12-04-td040/accept-v2.md`, sha256 `3667955a…e76c`) e plano
(`plano.md`, sha256 `96e3d09d…c1ce`), aprovados pelo proprietário a 2026-12-04.

**Porquê.** A decisão acima pôs a verificação «no start do show»: quem orquestra tinha de chamar a guarda e
respeitar o veredito. As rondas 8–8d do falsificador do TD-029 mostraram que essa fronteira não se fecha por testes:
esvaziar o argumento do pré-voo (K8–K11) deixava o show armar e tocar sobre WiFi ativo com o gate verde
(macOS e Linux medidos). Cada fecho por exemplo deslocava o sobrevivente seguinte.

**Decisão.**
1. **Abrir uma saída de rede exige uma prova em forma de tipo**, `led_hal::SaidaAutorizada`: campos privados, sem
   `Default`/`Clone`/serde, ligada aos alvos (endereço e porta) para que foi emitida. Só o led-hal a constrói:
   - `WifiBlockGuard::autorizar(alvos)` — UM `check()`; emite sse `Ok(())` (origem `Verificada`);
   - `WifiBlockGuard::autorizar_com_override(alvos, &AssumeNoWifi)` — com sonda falhada ou inexistente emite com
     origem `Override` (registada no journal); **WiFi ativo nunca emite**;
   - `SaidaAutorizada::so_loopback(alvos)` — função pura, sse todos os alvos são loopback (origem `SoLoopback`).
2. **O ponto de efeito é `OutputManager::open`** (led-daemon-bin), o único sítio que constrói as saídas DDP/Art-Net/
   sACN: um alvo que a prova não cobre é recusado **antes de qualquer socket**. A limitação dos construtores de saída
   a esse sítio é feita pelo **compilador**, e não por um teste estrutural: os lints do clippy (`disallowed-types` e
   `disallowed-methods` nos `clippy.toml` do led-daemon-bin e do led-protocols) e os `#[expect]` desses lints,
   contados por um gate (accept v4 do TD-040). O ponto autorizado `output.rs:776` (`OutputManager::open`) exige
   **revisão do proprietário** antes do merge: um envio a mais dentro dele fica dentro do ponto de confiança. O
   led-protocols não passa a depender do led-hal (o DAG não muda).
3. O caminho do pré-voo recebe a `WifiBlockGuard` **concreta**: uma guarda permissiva não compila nesse caminho
   (`PermissiveGuard` fica para o `Hal::new` e para simulador/testes, fora do daemon).
4. **D1 alterada** (decisão do proprietário, Q4): uma plataforma **sem sonda** com alvos de rede deixa de prosseguir
   com aviso e passa a **bloquear**; o operador pode afirmar com `--assume-no-wifi` (origem `Override`). Altera a D1
   do TD-029 de 2026-10-07 e o parágrafo «`WifiBlockGuard` retorna `ProbeUnavailable` (não-fatal)…» das
   Consequências acima.
5. A verificação continua **uma por abertura de palco, nunca no hot-path** (custo por frame zero).

**Correção de drift** (no texto da Decisão acima): a sonda Linux não lê `/sys/class/net/wl*/operstate`; uma
interface é WiFi por QUALQUER de 4 sinais (`wireless/`, `phy80211/`, `DEVTYPE=wlan`, nome `wl*`) e o estado vem do
`operstate` (TD-029, R8.5b). Fail-closed: um estado não reconhecido é indeterminado e bloqueia.

**Fora desta emenda.** O `lumyx-hwcheck` e o `led-player` (TD-041): o hwcheck passa a exigir a prova e por isso
recusa medir sobre WiFi até o TD-041 trazer uma flag explícita (origem `Medicao`); o player continua sem guarda.
Sabotagem deliberada de quem edita o led-hal (classe (b) do TD-029) continua a ser `review_required`.
