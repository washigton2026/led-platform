#!/usr/bin/env bash
# TD-040 — canários do clippy: o `clippy -D warnings` TEM de reprovar cada forma conhecida de abrir um socket sem prova.
#
# Corre IGUAL em local e na CI (job `test`, passo «Clippy — canários do TD-040»). Molde do td030_loom_gate.sh e do
# passo «Miri — canários do seqlock». Accept: ~/lumyx-evidence/2026-12-04-td040/accept-v4-adenda-2.md.
#
# Porquê: a fronteira do TD-040 fecha por arquitetura (os lints disallowed_types/disallowed_methods dos clippy.toml do
# led-daemon-bin e do led-protocols, accept v4). O clippy muda com o `stable` da CI, e a regressão já aconteceu uma vez
# (1.100.1: um `use std::net::{…}` deixou de disparar o lint e 5 `expect` ficaram por cumprir). Sem este passo, um
# clippy novo que deixe de apanhar uma forma passaria em silêncio: o C0 continua verde.
#
#   A. As 7 formas do falsificador (P2, P2a, P2b em thread_local!, P2c, P2d2, P2e2, P2f) e a P2inj (a sonda injetada
#      dentro de `vec![…]`, o A1 da ronda 1 do G2 — TD-040 adenda 4): cada patch em
#      td040_canarios/ é aplicado ao HEAD, corre o MESMO comando do passo Clippy, e o resultado TEM de ter exit != 0,
#      0 `error[E` e pelo menos um `error: use of a disallowed type|method` numa linha que o patch acrescenta.
#   B. N-cobertura (KB-016: o clippy ignora em silêncio uma entrada do clippy.toml que não resolve): uma sentinela por
#      crate usa cada entrada uma vez; cada entrada do clippy.toml do HEAD (sem as `allow-invalid`) TEM de aparecer
#      pelo nome num `error`, com um piso no nº de entradas.
#   C. A árvore é reposta depois de cada canário e tem de estar limpa no fim.
#   D. (adenda 5) A prova injetada é recusada num build RELEASE (o teste de integração e o da proveniência).
#   E. (adenda 5) Censo: cada nome de td040_censo_testes.txt aparece no `--list` do seu alvo (A6a).
#
# Um canário que já não aplica reprova: o canário tem de ser atualizado com o código.
set -euo pipefail
# O oráculo lê texto cru: na CI o ambiente traz CARGO_TERM_COLOR=always e o `error:` vinha embrulhado em ANSI, pelo que
# o P2 morto deu «disallowed=0» (run 48044995298, ubuntu L2691/L2774). Cobre o CLIPPY e o clippy das NCOB.
export CARGO_TERM_COLOR=never

DIR=scripts/gates/td040_canarios
FORMAS=(P2 P2a P2b P2c P2d2 P2e2 P2f P2inj)
# id:crate:clippy.toml:piso
NCOB=(
  "NCOB-D:led-daemon-bin:crates/led-daemon-bin/clippy.toml:44"
  "NCOB-P:led-protocols:crates/led-protocols/clippy.toml:15"
)
CLIPPY=(cargo clippy --workspace --all-targets --locked -- -D warnings)

OUT="${RUNNER_TEMP:-$(mktemp -d)}/td040-canarios"
mkdir -p "$OUT"
falha() { echo "::error::TD-040 canários do clippy: $*"; exit 1; }

if [ -n "${RUSTFLAGS:-}${CARGO_ENCODED_RUSTFLAGS:-}" ]; then falha "RUSTFLAGS externo definido."; fi
if [ -n "$(git status --porcelain)" ]; then git status --porcelain; falha "a árvore tem alterações antes dos canários; aplicam-se sobre o HEAD."; fi

repor() { git checkout -q -- . && git clean -fdq -- crates/led-daemon-bin crates/led-protocols; }
trap repor EXIT

# Oráculo: $1 = forma|ncob, $2 = patch, $3 = log, $4 = clippy.toml (ncob), $5 = piso (ncob).
oraculo() {
  python3 -I - "$@" <<'PY'
import re, sys
modo, patch, log = sys.argv[1], sys.argv[2], sys.argv[3]
texto = open(log, errors='replace').read()
linhas = texto.split('\n')
erros = []
for i, l in enumerate(linhas):
    m = re.match(r'error: use of a disallowed (?:type|method) `([^`]+)`', l)
    if m:
        loc = next((re.search(r'--> (\S+):(\d+):', x) for x in linhas[i + 1:i + 4] if '-->' in x), None)
        erros.append((m.group(1), loc.group(1) if loc else '?', int(loc.group(2)) if loc else -1))
if modo == 'forma':
    add, f, n = set(), None, 0
    for l in open(patch, errors='replace'):
        if l.startswith('+++ '):
            f = re.sub(r'^b/', '', l[4:].strip())
        elif l.startswith('@@'):
            n = int(re.search(r'\+(\d+)', l).group(1))
        elif f and not l.startswith('---') and not l.startswith('diff ') and not l.startswith('index '):
            if l.startswith('+'): add.add((f, n)); n += 1
            elif l.startswith(' '): n += 1
    dentro = sorted({e for e in erros if (e[1], e[2]) in add})
    print(f'disallowed={len(erros)} na_mutacao={len(dentro)} {dentro[:3]}')
    sys.exit(0 if dentro else 1)
toml, piso = open(sys.argv[4]).read(), int(sys.argv[5])
entradas = [m.group(1) for m in re.finditer(r'\{\s*path = "([^"]+)"(?![^}]*allow-invalid)[^}]*\}', toml)]
vistos = {e[0] for e in erros}
falta = [e for e in entradas if e not in vistos]
print(f'entradas={len(entradas)} piso={piso} vistas={len(entradas) - len(falta)} falta={falta}')
sys.exit(0 if len(entradas) >= piso and not falta else 1)
PY
}

corre() { # $1 id, $2 patch, resto = comando → deixa o exit em $code e o log em $log
  local id=$1 p=$2; shift 2
  [ -f "$p" ] || falha "$id: $p não existe."
  git apply --check "$p" 2>/dev/null || falha "$id: $p já não aplica ao código atual — atualizar o canário com o código."
  git apply "$p"
  log="$OUT/$id.txt"
  set +e
  "$@" > "$log" 2>&1
  code=$?
  set -e
  repor
  if grep -aqF $'\x1b[' "$log"; then falha "$id: o log tem sequências ANSI (ESC[) — o oráculo leria 0 erros."; fi
  if grep -aqE '^error\[E[0-9]+\]' "$log"; then cat "$log"; falha "$id não compilou — não prova nada."; fi
  if [ "$code" -eq 0 ]; then cat "$log"; falha "$id sobreviveu (exit 0) — o clippy deixou de apanhar esta forma."; fi
}

for id in "${FORMAS[@]}"; do
  corre "$id" "$DIR/$id.patch" "${CLIPPY[@]}"
  if ! r=$(oraculo forma "$DIR/$id.patch" "$log"); then
    cat "$log"; falha "$id: exit $code, mas nenhum disallowed numa linha do patch ($r)."
  fi
  echo "canário $id morto: exit $code · $r"
done

for e in "${NCOB[@]}"; do
  IFS=: read -r id crate toml piso <<< "$e"
  corre "$id" "$DIR/$id.patch" cargo clippy -p "$crate" --lib --locked -- -D warnings
  if ! r=$(oraculo ncob "$DIR/$id.patch" "$log" "$toml" "$piso"); then
    cat "$log"; falha "$id: N-cobertura do $toml falhou ($r)."
  fi
  echo "N-cobertura $id: exit $code · $r"
done

trap - EXIT
if [ -n "$(git status --porcelain)" ]; then git status --porcelain; falha "a árvore não ficou reposta depois dos canários."; fi
echo "td040 canários: ${#FORMAS[@]} formas mortas, ${#NCOB[@]} N-coberturas completas, árvore reposta."

# ── D. (adenda 5, P-b) a prova injetada é recusada num build RELEASE ─────────────────────────────────────────────
# A ronda G2 sobre a8b05c3 achou A2o/A2r: condicionar a recusa (ou a marca) a `cfg!(debug_assertions)` deixava o
# release abrir a saída com tudo verde, porque a CI só corre debug. O estrutural de forma exata fecha a classe; isto é
# a defesa em profundidade, em execução.
rel="$OUT/D-release.log"
set +e
cargo test --release --locked -p led-daemon-bin --test prova_injetada_recusada > "$rel" 2>&1; c1=$?
cargo test --release --locked -p led-hal --lib saida_autorizada::tests::a_proveniencia_vem_da_fonte_e_nao_do_nome >> "$rel" 2>&1; c2=$?
set -e
if grep -aqF $'\x1b[' "$rel"; then falha "D: o log do release tem sequências ANSI."; fi
if [ "$c1" -ne 0 ] || [ "$c2" -ne 0 ]; then cat "$rel"; falha "D: release com a prova injetada (exits $c1/$c2)."; fi
n=$(grep -ac '^test result: ok\. 1 passed; 0 failed' "$rel" || true)
if [ "$n" -ne 2 ]; then cat "$rel"; falha "D: esperados 2 resultados «1 passed; 0 failed» no release, vistos $n."; fi
echo "release: prova_injetada_recusada e a_proveniencia_vem_da_fonte_e_nao_do_nome ok (exits $c1/$c2)."

# ── E. (adenda 5, P-b) censo: os testes do TD-040 estão compilados e listados ─────────────────────────────────────
CENSO=scripts/gates/td040_censo_testes.txt
esperados=$(grep -v '^#' "$CENSO" | grep -c . || true)
if [ "$esperados" -lt 56 ]; then falha "E: o censo tem $esperados nomes (piso 56)."; fi
falta=0
while read -r pac alvo; do
  if [ "$alvo" = lib ]; then sel=(--lib); else sel=(--test "${alvo#test:}"); fi
  lst="$OUT/E-$pac-${alvo//:/_}.txt"
  set +e
  cargo test --locked -q -p "$pac" "${sel[@]}" -- --list --format terse > "$lst" 2>"$lst.err"; c=$?
  set -e
  if [ "$c" -ne 0 ]; then cat "$lst.err"; falha "E: --list de $pac $alvo falhou (exit $c)."; fi
  while read -r nome; do
    if ! grep -qxF "$nome: test" "$lst"; then echo "em falta: $pac $alvo $nome"; falta=$((falta + 1)); fi
  done < <(grep -v '^#' "$CENSO" | awk -v p="$pac" -v a="$alvo" '$1 == p && $2 == a {print $3}')
done < <(grep -v '^#' "$CENSO" | awk 'NF {print $1, $2}' | sort -u)
if [ "$falta" -ne 0 ]; then falha "E: $falta testes do TD-040 não estão compilados/listados."; fi
echo "censo: $esperados testes do TD-040 listados, falta=0."
