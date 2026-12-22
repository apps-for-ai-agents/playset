#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
out="${1:?usage: web/build-site.sh <out-dir>}"

if [ "$(uname)" = "Darwin" ]; then tc="+${RUSTUP_TOOLCHAIN:-1.100.0}"; else tc=""; fi
read -r -a cargo_cmd <<< "${PLAYSET_CARGO:-cargo $tc}"
target_dir="${PLAYSET_TARGET_DIR:-${CARGO_TARGET_DIR:-$root/target}}"

bash web/build.sh
"${cargo_cmd[@]}" build --release -p playset
rm -rf "${out:?}"
"$target_dir/release/playset" site gallery -o "$out"
