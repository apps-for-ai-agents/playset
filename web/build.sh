#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

dist="${PLAYSET_WEB_DIST:-$root/web/dist}"
profile="${PLAYSET_WEB_PROFILE:-wasm}"
target_dir="${PLAYSET_TARGET_DIR:-${CARGO_TARGET_DIR:-$root/target}}"
tools="${PLAYSET_TOOLS:-$root/.tools/bin}"
export PATH="$tools:$PATH"

if [ "$(uname)" = "Darwin" ]; then tc="+${RUSTUP_TOOLCHAIN:-1.100.0}"; else tc=""; fi
read -r -a cargo_cmd <<< "${PLAYSET_CARGO:-cargo $tc}"

CARGO_PROFILE_WASM_STRIP=false "${cargo_cmd[@]}" build --profile "$profile" --target wasm32-unknown-unknown -p playset-web

tmp="$(mktemp -d)"
trap 'rm -rf "${tmp:?}"' EXIT
mkdir -p "$tmp/in"
built="$target_dir/wasm32-unknown-unknown/$profile/playset_web.wasm"
if [ -n "${PLAYSET_BUILD_LOCK:-}" ]; then flock "$PLAYSET_BUILD_LOCK" cp "$built" "$tmp/in/playset_web.wasm"; else cp "$built" "$tmp/in/playset_web.wasm"; fi
raw="$tmp/in/playset_web.wasm"

bindgen_flags=(--target no-modules --no-typescript --out-dir "$tmp")
if [ "${PLAYSET_KEEP_NAMES:-0}" != "1" ]; then bindgen_flags+=(--remove-name-section --remove-producers-section); fi
wasm-bindgen "${bindgen_flags[@]}" "$raw"

mkdir -p "$dist"
opt="$(command -v wasm-opt || true)"
features=(--enable-bulk-memory --enable-bulk-memory-opt --enable-sign-ext --enable-mutable-globals --enable-nontrapping-float-to-int --enable-multivalue --enable-reference-types)
if [ -n "$opt" ]; then
  if [ "${PLAYSET_KEEP_NAMES:-0}" = "1" ]; then strip=(--debuginfo); else strip=(--strip-debug --strip-producers --strip-target-features); fi
  "$opt" "${WASM_OPT_LEVEL:--Oz}" "${strip[@]}" "${features[@]}" "$tmp/playset_web_bg.wasm" -o "$dist/playset_web_bg.wasm"
else
  echo "wasm-opt not found; the runtime is not optimised" >&2
  cp "$tmp/playset_web_bg.wasm" "$dist/playset_web_bg.wasm"
fi
cp "$tmp/playset_web.js" "$dist/playset_web.js"

node -e '
const fs = require("fs"), z = require("zlib")
const [raw, dist, optimised] = process.argv.slice(1)
const wasm = fs.readFileSync(dist + "/playset_web_bg.wasm")
const glue = fs.readFileSync(dist + "/playset_web.js")
const deflated = z.deflateRawSync(wasm, { level: 9, memLevel: 9 })
fs.writeFileSync(dist + "/playset_web_bg.wasm.deflate", deflated)
const br = (b) => z.brotliCompressSync(b, { params: { [z.constants.BROTLI_PARAM_QUALITY]: 11, [z.constants.BROTLI_PARAM_LGWIN]: 24 } }).length
const gz = (b) => z.gzipSync(b, { level: 9 }).length
const info = { raw_cargo: fs.statSync(raw).size, wasm: wasm.length, wasm_gzip: gz(wasm), wasm_brotli: br(wasm), wasm_deflate_raw: deflated.length, glue: glue.length, glue_gzip: gz(glue), wasm_opt: optimised === "1" }
fs.writeFileSync(dist + "/runtime.json", JSON.stringify(info, null, 1))
const kb = (n) => (n / 1024).toFixed(1).padStart(8) + " KiB"
console.log("cargo wasm              " + kb(info.raw_cargo))
console.log("runtime wasm            " + kb(info.wasm) + "   gzip" + kb(info.wasm_gzip) + "   brotli" + kb(info.wasm_brotli) + "   deflate-raw (embedded)" + kb(info.wasm_deflate_raw) + (info.wasm_opt ? "" : "   (not wasm-opt optimised)"))
console.log("bindgen glue js         " + kb(info.glue) + "   gzip" + kb(info.glue_gzip))
' "$raw" "$dist" "$([ -n "$opt" ] && echo 1 || echo 0)"
