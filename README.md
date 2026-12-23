# Playset

**Unity for AI agents.** A tiny 3D game engine that your coding agent drives to build
complete, good-looking games that play in any browser.

![Games made by Claude Code with Playset, each from one sentence](docs/hero.gif)

**One 18.2 MB binary. Unity's editor is 9.3 GB.**
Engine, physics, scripting, audio, headless playtester, MCP server and web exporter, all in it.

[**Play the gallery in your browser**](https://mikamika06.github.io/playset/): every game on it
was made by Claude Code from a one-sentence prompt.

```sh
# macOS (Apple silicon)
curl -L https://github.com/mikamika06/playset/releases/latest/download/playset-macos-arm64.tar.gz | tar xz && xattr -d com.apple.quarantine playset-macos-arm64/playset
# Linux x86_64
curl -L https://github.com/mikamika06/playset/releases/latest/download/playset-linux-x86_64.tar.gz | tar xz
# Windows x86_64: download playset-windows-x86_64.zip from the latest release
# From source (Rust, wasm-bindgen and wasm-opt for the web exporter)
git clone https://github.com/mikamika06/playset && cd playset && bash web/build.sh && cargo build --release -p playset
```

Then give your agent the tools:

```sh
claude mcp add playset -- /path/to/playset mcp
```

and ask for a game: *"Use playset to make a kart racing game on a tropical island where I race
five rivals over three laps, then export it as a web page."*

## What the agent gets

A game is one JavaScript file. The agent writes it, and Playset tells it the truth about it.

| MCP tool | What it does |
|---|---|
| `guide` | The whole API in one read: prefabs, controllers, camera, rules, tuning |
| `new_game` | A small, beatable starter for a genre |
| `check` | Script errors with line numbers, unknown names with "did you mean", things inside each other or under the ground, a camera that shows only sky |
| `playtest` | Bots at novice, good and expert skill play the real physics hundreds of times faster than real time, then report win rates, where and why runs fail, boredom, difficulty, and fixes measured by re-running with changed values |
| `screenshot` | The rendered frame, from the game camera or other angles |
| `clip` | A GIF or MP4 of a bot playing, plus a contact sheet the agent can look at |
| `export_web` | One self-contained HTML file: WebGPU with a WebGL2 fallback, sound, keyboard, gamepad and touch |
| `read_file`, `write_file`, `edit_file` | For clients without file tools: the game folder and nothing outside it |

The novice bot plays like a first-time human: a quarter second to react, a wobbly hand, and only
what the camera shows. When a first-timer can't make a bend, the report says where, how fast, and
what to change:

```
falls_here: a first-timer falls off at the bend near (1.5, 36.4, 22.7): 7 of 8 novice runs,
leaving the track at 11 m/s; the course turns 25 deg here right after a 2.3 m drop
fix: widen this bend or add a rail on its outside, or flatten the drop before it
```

## The gallery

| | Game | The prompt | Made in |
|---|---|---|---|
| <a href="https://mikamika06.github.io/playset/canyon-flyer/"><img src="gallery/canyon-flyer/cover.jpg" width="220" alt="Red Canyon Run"></a> | **[Red Canyon Run](https://mikamika06.github.io/playset/canyon-flyer/)** <br>[transcript](gallery/canyon-flyer/transcript.md) | Use playset to make a flying game where I pilot a little plane through rings across a red desert canyon at sunset, then export it as a web page. | 4 min, 1 prompt, 29 agent turns |
| <a href="https://mikamika06.github.io/playset/island-kart/"><img src="gallery/island-kart/cover.jpg" width="220" alt="Palm Cove Grand Prix"></a> | **[Palm Cove Grand Prix](https://mikamika06.github.io/playset/island-kart/)** <br>[transcript](gallery/island-kart/transcript.md) | Use playset to make a kart racing game on a tropical island where I race five rivals over three laps, then export it as a web page. | 2 min, 1 prompt, 27 agent turns |
| <a href="https://mikamika06.github.io/playset/fox-islands/"><img src="gallery/fox-islands/cover.jpg" width="220" alt="Fox Islands"></a> | **[Fox Islands](https://mikamika06.github.io/playset/fox-islands/)** <br>[transcript](gallery/fox-islands/transcript.md) | Use playset to make a 3D platformer where a little fox hops across floating sky islands collecting gems to reach a flag, then export it as a web page. | 7 min, 1 prompt, 28 agent turns |
| <a href="https://mikamika06.github.io/playset/sky-marble/"><img src="gallery/sky-marble/cover.jpg" width="220" alt="Sky Marble"></a> | **[Sky Marble](https://mikamika06.github.io/playset/sky-marble/)** <br>[transcript](gallery/sky-marble/transcript.md) | Use playset to make a marble game where I roll a glass marble down a twisting track in the sky, past ramps and spinning bars, to reach the goal, then export it as a web page. | 12 min, 1 prompt, 25 agent turns |
| <a href="https://mikamika06.github.io/playset/lantern-village/"><img src="gallery/lantern-village/cover.jpg" width="220" alt="Lantern Lake"></a> | **[Lantern Lake](https://mikamika06.github.io/playset/lantern-village/)** <br>[transcript](gallery/lantern-village/transcript.md) | Use playset to make a cozy top-down game where I light the lanterns around a lakeside village at dusk before the night falls, then export it as a web page. | 6 min, 1 prompt, 72 agent turns |
| <a href="https://mikamika06.github.io/playset/space-run/"><img src="gallery/space-run/cover.jpg" width="220" alt="Starhopper"></a> | **[Starhopper](https://mikamika06.github.io/playset/space-run/)** <br>[transcript](gallery/space-run/transcript.md) | Use playset to make a game where I fly a little spaceship through an asteroid field to reach a space station, then export it as a web page. | 16 min, 1 prompt, 22 agent turns |
| <a href="https://mikamika06.github.io/playset/skeleton-siege/"><img src="gallery/skeleton-siege/cover.jpg" width="220" alt="Skeleton Siege"></a> | **[Skeleton Siege](https://mikamika06.github.io/playset/skeleton-siege/)** <br>[transcript](gallery/skeleton-siege/transcript.md) | Use playset to make a twin-stick shooter where a little robot defends a castle courtyard from waves of skeletons, then export it as a web page. | 2 min, 1 prompt, 44 agent turns |

Each game folder in [`gallery/`](gallery) holds the game, the exact prompt, the time, the number
of agent turns, the cost, and the full transcript of the Claude Code session. Every run started
in a new empty folder with no settings, CLAUDE.md, memory or skills, and the only MCP server was
Playset's. The agents had no other tools at all: no shell and none of Claude Code's own file
tools. They wrote each game through Playset's tools, which reach only that folder.

## Numbers

Measured on 22 and 23 December 2026.

| | Playset 0.1 | Unity 6.7 LTS |
|---|---|---|
| Install size, Linux | 18.2 MB, one binary | 9.26 GB editor, 16.87 GB with Web Build Support |
| Install size, macOS | | 10.64 GB editor |
| Exported web game | 3.2 MB, one HTML file | |
| First frame in the browser, M4 Max | 220 ms WebGPU, 310 ms WebGL2 | |
| Frame rate in the browser | 60 fps, p95 16.8 ms, on both backends | |
| Headless playtest speed | 1,000 to 7,800 times real time | |

## What's inside

Rust, in eleven small crates: a wgpu renderer (PBR and toon lighting, shadows, sky and fog, bloom,
AO, water, particles, a HUD), Rapier physics with tuned controllers (platformer, kart, marble,
twin-stick, top-down, flyer), QuickJS for scripts natively and the browser's own JavaScript on the
web, a synth for sound effects and music, 128 procedural low-poly prefabs, and the playtester.
[DESIGN.md](DESIGN.md) explains how it fits together; [AGENTS.md](AGENTS.md) is the guide agents
read.

Playset runs natively on macOS and Linux (Windows builds come from the release workflow) and in any browser with WebGPU or WebGL2.

## Licence

MIT. Playset is not affiliated with or endorsed by Unity Technologies. Unity is a trademark of
Unity Technologies.
