# Playset: Unity for AI agents

Playset is a small 3D game engine with game-sized building blocks (controllers, tracks, races,
waves, 128 prefabs) in one 18 MB file that your coding agent drives through MCP: it writes the
game, bots playtest it at three skill levels and say where players fail, and it exports one HTML
file that plays in any browser.

![Claude Code makes a canyon flying game from one sentence; Playset's check catches a soft-lock and its playtest calls the game too easy; Claude adds rock spires and tunes them until novice bots win 5 of 8; the game plays in a browser](docs/hero.gif)

**[Play the gallery in your browser](https://apps-for-ai-agents.github.io/playset/)**: 7 games, each
made by Claude Code from one sentence with only Playset's tools, in 1 to 12 minutes for $0.34 to $1.25 each.
Every transcript is in the repo.

**18 MB, against 9.3 GB for Unity's editor**: engine, physics, scripting, audio, playtester, MCP
server and web exporter in one binary.

```sh
# macOS (Apple silicon)
curl -L https://github.com/apps-for-ai-agents/playset/releases/latest/download/playset-macos-arm64.tar.gz | tar xz
claude mcp add playset -- "$PWD/playset-macos-arm64/playset" mcp
# Linux x86_64
curl -L https://github.com/apps-for-ai-agents/playset/releases/latest/download/playset-linux-x86_64.tar.gz | tar xz
claude mcp add playset -- "$PWD/playset-linux-x86_64/playset" mcp
```

Windows x86_64: download `playset-windows-x86_64.zip` from the latest release. If macOS refuses a
binary downloaded in a browser, run `xattr -d com.apple.quarantine playset-macos-arm64/playset`
once (curl does not set that flag). From source, with Rust, Node,
`cargo install wasm-bindgen-cli --version 0.2.130` and `wasm-opt` on the path:
`git clone https://github.com/apps-for-ai-agents/playset && cd playset && bash web/build.sh && cargo build --release -p playset`.

Then ask: *"Use playset to make a kart racing game on a tropical island where I race five rivals
over three laps, then export it as a web page."* What the agent gets back is a report like this
one, from the Fox Sky Hop gallery game:

```
beatable: novice 5/8, good 8/8, expert 8/8; fastest win 15.6 s
falls_here: a first-timer misses the jump near (8.6, 3.4, 26.8): 5 of 8 novice runs
  (good 0/8, expert 0/8) leave the lip at 4 m/s and drop into the 2.0 m gap
why: line 26: g.spawn("floating_island", { at: p, params: { radius: r, depth: r * 1.4, seed: i + 3 } })
fix: shorten the gap or widen the landing, add a catch platform under it, or lengthen the
  run-up so players arrive faster
```

## What the agent gets

A game is one JavaScript file. The agent writes it, and Playset tells it the truth about it.
Every tool reads and writes only inside the folder the server runs in.

| MCP tool | What it does |
|---|---|
| `guide` | The whole API in one read: prefabs, controllers, camera, rules, tuning |
| `api_search` | Finds a function, prefab, option or colour by name, with "did you mean" |
| `new_game` | A small, beatable starter for a genre |
| `check` | Script errors with line numbers, unknown names with "did you mean", things inside each other or under the ground, a camera that shows only sky, a game you lose by reading the controls, a goal you can fly past forever |
| `playtest` | Bots at novice, good and expert skill play the real physics at 100 to 3,000 times real time, then report win rates, where and why runs fail, boredom, difficulty, and fixes measured by re-running with changed values |
| `run_steps` | Exact key presses frame by frame, with the player's position every 0.5 s, events and errors |
| `screenshot` | The rendered frame, from the game camera or other angles |
| `clip` | A GIF or MP4 of a bot playing, plus a contact sheet the agent can look at |
| `export_web` | One self-contained HTML file: WebGPU with a WebGL2 fallback, sound, keyboard, gamepad and touch |
| `read_file`, `write_file`, `edit_file` | For clients without file tools |

The novice bot is a slower, noisier bot that sees only the camera view: it reads the controls for
a couple of seconds before its first input, reacts a quarter second late, steers with a wobbly
hand and brakes too late. When it can't make a bend, the report says where, how fast, and what
to change:

```
falls_here: a first-timer falls off at the bend near (1.5, 36.4, 22.7): 7 of 8 novice runs,
leaving the track at 11 m/s; the course turns 25 deg here right after a 2.3 m drop
fix: widen this bend or add a rail on its outside, or flatten the drop before it
```

## Playset against plain Claude Code

[![Side by side: the same kart prompt given to Claude Code with Playset and to plain Claude Code](docs/vs-plain-claude-code.jpg)](docs/vs-plain-claude-code.jpg)

One kart prompt, the same model, one run each:

| | Claude Code with Playset | Plain Claude Code |
|---|---|---|
| Time | **4 min 48 s** | 11 min 53 s |
| Cost | **$0.25** | $2.40 |
| What it wrote | 8 lines of `game.js` | 1,186 lines of HTML and JavaScript, its own renderer, physics and rival AI |
| Did it test the game? | 4 playtests of 18 bot races: every bot won, so it sped the rivals up; then no novice won, so it settled in between at novice 3 of 6 | No: "I haven't run it in a browser" |
| Does it play? | Yes, 3 laps with no errors | Yes, 3 laps with no errors, and a fuller race UI (minimap, standings, results table) |

Plain Claude Code can write a working kart race blind. Playset made one in 40 % of the time for a
tenth of the cost, and its difficulty was measured, not guessed. How it was run is in
[DESIGN.md](DESIGN.md#playset-against-plain-claude-code-measured-on-23-dec-2026).

## The gallery

| | Game | The prompt | Made in |
|---|---|---|---|
| <a href="https://apps-for-ai-agents.github.io/playset/canyon-flyer/"><img src="gallery/canyon-flyer/cover.jpg" width="220" alt="Canyon Ringrunner: a small yellow plane flies toward golden rings over a low-poly red desert canyon at sunset"></a> | **[Canyon Ringrunner](https://apps-for-ai-agents.github.io/playset/canyon-flyer/)** <br>[transcript](gallery/canyon-flyer/transcript.md) | Use playset to make a flying game where I pilot a little plane through rings across a red desert canyon at sunset, then export it as a web page. | 2 min, 1 prompt, 20 agent turns |
| <a href="https://apps-for-ai-agents.github.io/playset/island-kart/"><img src="gallery/island-kart/cover.jpg" width="220" alt="Palm Cove Grand Prix: a red kart chases rival karts down a palm-lined island track on lap 1 of 3"></a> | **[Palm Cove Grand Prix](https://apps-for-ai-agents.github.io/playset/island-kart/)** <br>[transcript](gallery/island-kart/transcript.md) | Use playset to make a kart racing game on a tropical island where I race five rivals over three laps, then export it as a web page. | 2 min, 1 prompt, 27 agent turns |
| <a href="https://apps-for-ai-agents.github.io/playset/fox-islands/"><img src="gallery/fox-islands/cover.jpg" width="220" alt="Fox Sky Hop: a fox on a floating grass island in the sky, with gems and a checkered finish arch ahead"></a> | **[Fox Sky Hop](https://apps-for-ai-agents.github.io/playset/fox-islands/)** <br>[transcript](gallery/fox-islands/transcript.md) | Use playset to make a 3D platformer where a little fox hops across floating sky islands collecting gems to reach a flag, then export it as a web page. | 1 min, 1 prompt, 21 agent turns |
| <a href="https://apps-for-ai-agents.github.io/playset/sky-marble/"><img src="gallery/sky-marble/cover.jpg" width="220" alt="Sky Marble: a glass marble on a green track floating among the clouds, with ramps ahead"></a> | **[Sky Marble](https://apps-for-ai-agents.github.io/playset/sky-marble/)** <br>[transcript](gallery/sky-marble/transcript.md) | Use playset to make a marble game where I roll a glass marble down a twisting track in the sky, past ramps and spinning bars, to reach the goal, then export it as a web page. | 12 min, 1 prompt, 25 agent turns |
| <a href="https://apps-for-ai-agents.github.io/playset/space-run/"><img src="gallery/space-run/cover.jpg" width="220" alt="Asteroid Run: a small spaceship flies through a dark asteroid field"></a> | **[Asteroid Run](https://apps-for-ai-agents.github.io/playset/space-run/)** <br>[transcript](gallery/space-run/transcript.md) | Use playset to make a game where I fly a little spaceship through an asteroid field to reach a space station, then export it as a web page. | 1 min, 1 prompt, 21 agent turns |
| <a href="https://apps-for-ai-agents.github.io/playset/skeleton-siege/"><img src="gallery/skeleton-siege/cover.jpg" width="220" alt="Skeleton Siege: a little robot in a stone courtyard fights skeletons on wave 4 of 5"></a> | **[Skeleton Siege](https://apps-for-ai-agents.github.io/playset/skeleton-siege/)** <br>[transcript](gallery/skeleton-siege/transcript.md) | Use playset to make a twin-stick shooter where a little robot defends a castle courtyard from waves of skeletons, then export it as a web page. | 7 min, 1 prompt, 59 agent turns |
| <a href="https://apps-for-ai-agents.github.io/playset/bunny-garden/"><img src="gallery/bunny-garden/cover.jpg" width="220" alt="Bunny Bop: a fenced vegetable garden with nine holes and carrots, and a bunny being bopped"></a> | **[Bunny Bop](https://apps-for-ai-agents.github.io/playset/bunny-garden/)** <br>[transcript](gallery/bunny-garden/transcript.md) | Use playset to make a click-to-play game where I bop the bunnies popping out of a vegetable garden before they eat all the carrots, then export it as a web page. | 1 min, 1 prompt, 27 agent turns |

Each game folder in [`gallery/`](gallery) holds the game, the exact prompt, the time, the number
of agent turns, the cost, and the full transcript of the Claude Code session. Every run started
in a new empty folder with no settings, CLAUDE.md, memory or skills, and the only MCP server was
Playset's. The agents had no other tools at all: no shell and none of Claude Code's own file
tools. They wrote each game through Playset's tools, which reach only that folder.

These are picked, not first tries: each game is the best of 2 to 6 runs of its prompt (Bunny Bop
2, Canyon Ringrunner and Fox Sky Hop 3, the kart race, Sky Marble and Asteroid Run 4, Skeleton
Siege 6), and two other prompts never made a game good enough to show. Expect a first run of your
own sentence to need a follow-up or two.

## Is Playset a Unity alternative?

For small 3D games that a coding agent builds and that should play in a browser, yes: the agent
writes the game as one JavaScript file from Playset's controllers and prefabs, playtests it with
bots, and exports a single HTML file, with a tool that is 18 MB instead of a 9.26 GB editor. It is
a separate engine, not Unity: it does not open Unity projects or assets and does not connect to
the Unity editor, so it is not a Unity MCP server. If you want your agent working inside the Unity
editor, use Unity's own MCP tools.

## Numbers

Measured on 22 and 23 December 2026.

| | Playset 0.1 | Unity 6.7 LTS |
|---|---|---|
| Install size, Linux | 18.2 MB, one binary | 9.26 GB editor, 16.87 GB with Web Build Support |
| Install size, macOS | | 10.64 GB editor |
| Exported web game | 3.2 MB, one HTML file | |
| First frame in the browser, M4 Max | 220 ms WebGPU, 310 ms WebGL2 | |
| Frame rate in the browser | 60 fps, p95 16.8 ms, on both backends | |
| Headless playtest speed, 6 threads, M4 Max | 100 to 3,000 times real time across the gallery: about 100 for the twin-stick shooter, 160 for the kart race, 300 to 800 for the flying, platform and marble games, 3,000 for the click game ([method](DESIGN.md#playtest-speed-measured-on-23-dec-2026)) | |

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
