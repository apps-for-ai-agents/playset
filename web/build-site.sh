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
python3 - "$out/index.html" <<'PY'
import sys
path = sys.argv[1]
html = open(path, encoding="utf-8").read()
old_head = """<title>Playset games</title>
<meta name="description" content="3D games made by a coding agent with Playset. Every one plays in the browser from a single file.">
<meta property="og:title" content="Playset games">
<meta property="og:description" content="3D games made by a coding agent with Playset. Every one plays in the browser from a single file.">"""
old_top = """<div class="mark"><i></i>Playset</div>
<h1>Games an <em>agent</em> made.</h1>"""
new_top = """<h1 class="mark"><i></i>Playset: Unity for AI agents</h1>
<p class="big">Games an <em>agent</em> made.</p>"""
assert html.count(old_head) == 1 and html.count(old_top) == 1, "web/site/index.html changed: update web/build-site.sh"
html = html.replace(old_head, '<title>Playset: Unity for AI agents, a 3D engine with playtest bots</title>\n<meta name="description" content="An 18 MB 3D game engine your coding agent drives. It writes the game, bots playtest it at three skill levels, and it exports one HTML file for any browser.">\n<link rel="canonical" href="https://apps-for-ai-agents.github.io/playset/">\n<meta property="og:type" content="website">\n<meta property="og:site_name" content="Playset">\n<meta property="og:title" content="Playset: Unity for AI agents">\n<meta property="og:description" content="Seven 3D games Claude Code made with Playset from one sentence each. Each one plays in your browser from a single HTML file.">\n<meta property="og:url" content="https://apps-for-ai-agents.github.io/playset/">\n<meta property="og:image" content="https://apps-for-ai-agents.github.io/playset/social-preview.png">\n<meta property="og:image:width" content="1280">\n<meta property="og:image:height" content="640">\n<meta property="og:image:alt" content="Playset, Unity for AI agents: 3D games Claude Code made, with the playtest report that says where players fail">\n<meta name="twitter:card" content="summary_large_image">\n<meta name="twitter:title" content="Playset: Unity for AI agents">\n<meta name="twitter:description" content="Seven 3D games Claude Code made with Playset from one sentence each. Each one plays in your browser from a single HTML file.">\n<meta name="twitter:image" content="https://apps-for-ai-agents.github.io/playset/social-preview.png">\n<meta name="twitter:image:alt" content="Playset, Unity for AI agents: 3D games Claude Code made, with the playtest report that says where players fail">\n<script type="application/ld+json">{"@context":"https://schema.org","@type":"SoftwareApplication","name":"Playset","description":"Playset is Unity for AI agents: a small 3D game engine in one 18 MB file that a coding agent drives through MCP. It writes the game, bots playtest it at three skill levels, and it exports one HTML file that plays in any browser.","applicationCategory":"GameApplication","applicationSubCategory":"Game engine","operatingSystem":"macOS, Linux, Windows","softwareVersion":"0.1.0","fileSize":"18 MB","downloadUrl":"https://github.com/apps-for-ai-agents/playset/releases/latest","offers":{"@type":"Offer","price":"0","priceCurrency":"USD"},"isAccessibleForFree":true,"license":"https://github.com/apps-for-ai-agents/playset/blob/main/LICENSE","codeRepository":"https://github.com/apps-for-ai-agents/playset","sameAs":["https://github.com/apps-for-ai-agents/playset"],"url":"https://apps-for-ai-agents.github.io/playset/","image":"https://apps-for-ai-agents.github.io/playset/social-preview.png","screenshot":["https://apps-for-ai-agents.github.io/playset/canyon-flyer/cover.jpg","https://apps-for-ai-agents.github.io/playset/island-kart/cover.jpg"],"author":{"@type":"Person","name":"mikamika06","url":"https://github.com/mikamika06"}}</script>\n<script data-goatcounter="https://mikamika06.goatcounter.com/count" async src="https://gc.zgo.at/count.js"></script>\n<style>h1.mark{margin:0;line-height:1.5;max-width:none}.big{margin:26px 0 12px;font-size:clamp(40px,6.4vw,76px);line-height:.98;font-weight:900;letter-spacing:-.025em;max-width:14ch}.big em{font-style:normal;background:linear-gradient(90deg,var(--accent),var(--accent2));-webkit-background-clip:text;background-clip:text;color:transparent}</style>').replace(old_top, new_top)
open(path, "w", encoding="utf-8").write(html)
PY
cp docs/social-preview.png "$out/social-preview.png"
