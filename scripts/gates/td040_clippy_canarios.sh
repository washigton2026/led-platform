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
#   E. (adenda 5) Censo: cada nome de td040_censo_testes.txt aparece no `--list` do seu alvo (A6a); (adenda 6 rev. 3)
#      e cada alvo do censo está na seleção do `cargo test --workspace` (sem `test = false`/`harness = false`).
#   D0. (adenda 6 rev. 3, corre primeiro) sem build.rs, .cargo nem os cortes de lints/features do cargo, sem compilar.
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

# ── D0. (adenda 6, rev. 3) o que muda a compilação fora do código, verificado sem compilar ─────────────────────────
# Os gates de estrutura (led-daemon-bin `testes_td040_estrutura`) e do selo (led-hal) já reprovam isto, mas são testes:
# se a mutação parte o build (B3-toml-esc/-multi da G2: um `--cfg` global num .cargo/config.toml a ligar o cfg dos
# testes), eles nem correm e o vermelho vem de um acaso (dev-dependências sob esse cfg). Aqui, a mesma regra sem
# compilar nada. As agulhas são montadas aos bocados para que este ficheiro não se apanhe a si próprio (nem aos gates
# do led-hal e do led-daemon-bin que leem os .sh).
[ -f Cargo.toml ] && [ -d crates/led-hal ] || falha "D0: não estou na raiz do workspace."
cl='cap-''lints'; cf='cargo-''features'
# (rev. 4) só os caminhos exatos que o leitor dos gates também salta (`PODADOS` em testes_td040_estrutura.rs)
poda=(-path ./target -prune -o -path ./.git -prune -o -path ./console-web/node_modules -prune -o -path ./spike/react/node_modules -prune -o -path ./crates/led-console-bin/contract/node_modules -prune -o)
d0=$(find . "${poda[@]}" \( -name build.rs -o -name .cargo \) -print)
if [ -n "$d0" ]; then echo "$d0"; falha "D0: build.rs ou configuração do cargo no repo."; fi
set +e
d0=$(find . "${poda[@]}" -type f \( -name '*.toml' -o -name '*.yml' -o -name '*.yaml' -o -name '*.sh' -o -name '*.py' \) \
  -print0 | xargs -0 grep -l -e "$cl" -e "$cf"); c=$?
set -e
if [ "$c" -eq 0 ]; then echo "$d0"; falha "D0: $cl/$cf no repo."; fi
if [ "$c" -ne 123 ] && [ "$c" -ne 1 ]; then falha "D0: a procura de $cl/$cf falhou (exit $c)."; fi
echo "estática: sem build.rs, sem .cargo, sem $cl nem $cf."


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
if [ "$esperados" -lt 69 ]; then falha "E: o censo tem $esperados nomes (piso 69)."; fi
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
# (adenda 6, rev. 3) O `--lib`/`--test` explícito acima corre mesmo com `test = false` ou `harness = false` no alvo, mas
# o `cargo test --workspace` da CI não: um `test = false` no [lib] do led-daemon-bin calava todos os gates do TD-040
# desse alvo com tudo verde (ataque B4-testfalse da G2). Cada alvo do censo tem de estar na MESMA seleção que a CI
# compila como teste (artefacto com profile.test), e é este script, fora dos alvos vigiados, que o confere.
nr="$OUT/E-no-run.json"
set +e
cargo test --workspace --locked --no-run --message-format=json > "$nr" 2>"$nr.err"; c=$?
cargo metadata --no-deps --locked --format-version 1 > "$OUT/E-metadata.json" 2>>"$nr.err"; c2=$?
set -e
if [ "$c" -ne 0 ] || [ "$c2" -ne 0 ]; then cat "$nr.err"; falha "E: cargo test --workspace --no-run / metadata falhou (exits $c/$c2)."; fi
set +e
python3 -I - "$nr" "$OUT/E-metadata.json" "$CENSO" <<'PY'
import json, sys
nr, meta, censo = sys.argv[1:4]
nome_por_manifest = {p["manifest_path"]: p["name"] for p in json.load(open(meta))["packages"]}
vistos = set()
for linha in open(nr):
    try:
        m = json.loads(linha)
    except ValueError:
        continue
    if m.get("reason") != "compiler-artifact" or not m.get("profile", {}).get("test"):
        continue
    pac, t = nome_por_manifest.get(m.get("manifest_path")), m["target"]
    if "test" in t["kind"]:
        vistos.add((pac, "test:" + t["name"]))
    elif any(k in ("lib", "rlib") for k in t["kind"]):
        vistos.add((pac, "lib"))
pedidos = {tuple(l.split()[:2]) for l in open(censo) if l.strip() and not l.startswith("#")}
falta = sorted(pedidos - vistos)
for p in falta:
    print("fora da seleção da CI (test = false / harness = false?):", *p)
sys.exit(1 if falta else 0)
PY
c=$?
set -e
if [ "$c" -ne 0 ]; then falha "E: alvos do censo fora da seleção de teste da CI."; fi
echo "censo: os $(grep -v '^#' "$CENSO" | awk 'NF {print $1, $2}' | sort -u | wc -l) alvos do censo estão na seleção do cargo test --workspace."
