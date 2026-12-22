#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

tc=${TOOLCHAIN:+"+$TOOLCHAIN"}
target=""
bloat=0
wasm=0
while [ $# -gt 0 ]; do
  case "$1" in
    --target) target="$2"; shift 2 ;;
    --bloat) bloat="$2"; shift 2 ;;
    --wasm) wasm=1; shift ;;
    *) echo "usage: scripts/sizes.sh [--target TRIPLE] [--bloat N] [--wasm]" >&2; exit 2 ;;
  esac
done

host=$(rustc $tc -vV | sed -n 's/^host: //p')
target=${target:-$host}
tdir=${CARGO_TARGET_DIR:-target}
commit=${COMMIT:-$(git rev-parse --short HEAD 2>/dev/null || echo unknown)}
dirty=$(git status --porcelain 2>/dev/null | grep -q . && echo "+dirty" || true)
exe=""
case "$target" in *windows*) exe=".exe" ;; esac

human() {
  awk -v b="$1" 'BEGIN { if (b >= 1048576) printf "%.2f MiB", b / 1048576; else printf "%.1f KiB", b / 1024 }'
}

report() {
  local label="$1" file="$2"
  local raw gz
  raw=$(wc -c < "$file" | tr -d ' ')
  gz=$(gzip -9c "$file" | wc -c | tr -d ' ')
  printf '%-34s %12s bytes  %10s   gzip -9 %10s bytes  %10s\n' "$label" "$raw" "$(human "$raw")" "$gz" "$(human "$gz")"
}

echo "commit $commit$dirty  host $host  rustc $(rustc $tc -V | cut -d' ' -f2)  $(date -u +%Y-%m-%dT%H:%MZ)"

cargo $tc build --release -p playset --bin playset --target "$target" >&2
report "playset ($target)" "$tdir/$target/release/playset$exe"

if [ "$wasm" = 1 ]; then
  cargo $tc build --profile wasm -p playset-web --lib --target wasm32-unknown-unknown >&2
  report "playset_web.wasm (pre-bindgen)" "$tdir/wasm32-unknown-unknown/wasm/playset_web.wasm"
fi

if [ "$bloat" != 0 ]; then
  json=$(CARGO_PROFILE_RELEASE_STRIP=false CARGO_TARGET_DIR="$tdir/bloat" \
    cargo $tc bloat --release -p playset --bin playset --target "$target" --crates -n "$bloat" --message-format json 2>/dev/null)
  printf '%s' "$json" | python3 -c '
import json, sys
d = json.load(sys.stdin)
text = d["text-section-size"]
size = d["file-size"]
print(f"bloat: file {size} bytes, .text {text} bytes (unstripped build)")
for c in d["crates"]:
    n, b = c["name"], c["size"]
    print(f"  {b:>10}  {100 * b / text:5.1f}%  {n}")
'
fi
