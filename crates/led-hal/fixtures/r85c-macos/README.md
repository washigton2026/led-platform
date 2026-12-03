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
| `ifconfig_en1_inativa.txt` | `ifconfig en1` — Thunderbolt 1, **inativa** (não é WiFi; outro formato de interface inativa) | 0 |
| `ifconfig_en0_wifi_off.txt` | `ifconfig en0` — a interface Wi-Fi com o **WiFi desligado** (flags `UP,RUNNING`, `status: inactive`); capturado pelo proprietário em 2026-11-28, MAC em `02:00:5e:00:00:02` (o do en0 acima) e sem a linha `Wi-Fi Power (en0): Off`, que é do `networksetup -getairportpower` e não do `ifconfig` | 0 |
| `ifconfig_en99_inexistente.stderr.txt` | stderr de `ifconfig en99` (interface inexistente); stdout vazio | 1 |
| `networksetup_sem_wifi.DERIVADA.txt` | **DERIVADA**: a captura real menos o bloco `Wi-Fi` | — |

## Limites (declarados)
- **WiFi inativa:** capturada pelo proprietário em 2026-11-28 (`ifconfig_en0_wifi_off.txt`); até aí usava-se a
  captura do `en1`, que fica como caso à parte (outra interface inativa, não WiFi).
- **Sem WiFi:** este Mac tem porta Wi-Fi. A lista sem Wi-Fi é DERIVADA da real (só o bloco Wi-Fi removido), e não
  capturada.
