# Fixtures R8.5c — saídas REAIS do macOS (TD-029)

Capturadas em 2026-10-11 neste Mac (macOS 14.8.9, build 23J631, x86_64), com os comandos que a sonda corre
(`/usr/sbin/networksetup -listallhardwareports`, `/sbin/ifconfig <iface>`).
Anonimizadas: os MAC passaram a `02:00:5e:00:00:NN` (mapeamento estável por valor), o IPv4 a `192.0.2.10/.255`
(TEST-NET-1) e o IPv6 a `fe80::200:5eff:fe00:1` / `2001:db8::10`. O resto, incluindo espaços e tabs, é byte a byte o
que o comando escreveu.

| ficheiro | origem | exit |
|---|---|---|
| `networksetup_com_wifi.txt` | `networksetup -listallhardwareports` (porta Wi-Fi = en0) | 0 |
| `ifconfig_en0_ativa.txt` | `ifconfig en0` — a interface Wi-Fi, **ativa** | 0 |
| `ifconfig_en1_inativa.txt` | `ifconfig en1` — Thunderbolt 1, **inativa** (ver o limite abaixo) | 0 |
| `ifconfig_en99_inexistente.stderr.txt` | stderr de `ifconfig en99` (interface inexistente); stdout vazio | 1 |
| `networksetup_sem_wifi.DERIVADA.txt` | **DERIVADA**: a captura real menos o bloco `Wi-Fi` | — |

## Limites (declarados)
- **WiFi inativa:** desligar o WiFi deste Mac é uma alteração das definições de sistema e corta a rede da sessão, e
  não foi feita. O estado «inativo» usa a captura real de uma interface inativa deste Mac (`en1`): o formato do
  `ifconfig` é o mesmo, mas não é a interface Wi-Fi. A captura de `ifconfig en0` com o WiFi desligado fica pedida ao
  operador.
- **Sem WiFi:** este Mac tem porta Wi-Fi. A lista sem Wi-Fi é DERIVADA da real (só o bloco Wi-Fi removido), e não
  capturada.
