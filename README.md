# ZEROFRAME

![ZEROFRAME — AURA SPECOPS V, Game Dev edition](assets/banner-hero.png)

**ZEROFRAME** is a native Rust desktop workspace for building games *with* an
AI agent. Chat, editor, terminal, planning, previews and game-development
workflows live in one window — and in v0.9 the loop closes: **the agent
finally sees the game it is building.**

[![version](https://img.shields.io/badge/version-0.9.0-e5484d)](#start-a-project)
[![license](https://img.shields.io/badge/license-MIT-3fb27f)](LICENSE)
[![rust](https://img.shields.io/badge/rust-2021%20edition-dea584)](https://www.rust-lang.org)
![platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows-5c6478)

---

## The loop that makes it a game harness

![The closed build-and-see loop](assets/diagram-loop.png)

Before v0.9 an agent worked blind: it edited files and hoped. Now ZEROFRAME
watches the build, captures the game window on your platform — `PrintWindow`
on Windows, `grim` on Wayland, `xdotool`+ImageMagick on X11 — and **attaches
the frame to the conversation**. One *Send to agent* click, or the *Auto-send*
toggle for a continuous edit → build → capture → see → fix cycle. Every
capture lands in a session strip, and the compare view shows previous and
current frames side by side.

## The workspace

| Launcher — chat, sessions, targets | Channels — CLI sessions & plugins |
|---|---|
| ![ZEROFRAME launcher](assets/launcher.png) | ![Unified channels hub](assets/channels.png) |

- **Chat with any provider** — Nous Portal, OpenRouter, OpenAI, Anthropic,
  Google, DeepSeek, xAI, local models and 20+ more. Credential pools rotate
  keys automatically; the `codex/*` transport rides a ChatGPT account pool.
- **Editor with game syntax** — GDScript and Godot scene files (`.tscn`,
  `.tres`) ship with real highlighting; Rust, Python, TS/JS and more built in.
- **Artifact previews** — web builds served and screenshotted, Android APKs
  grabbed from a device, Godot projects and native binaries captured from
  their window.
- **Channels** — Telegram, Discord, Slack, WhatsApp, iMessage, Signal,
  Matrix, Teams, email: the same agent, full tool access.
- **Planning & boards** — kanban, delegation, cron, webhooks and skills that
  load into the prompt automatically.

## Start a project

1. Linux: run `./scripts/install.sh` with Rust, Cargo, a C compiler, pkg-config and OpenSSL development files installed. The desktop app uses X11 or XWayland. Python 3 runs the optional game tools.
   Windows: unpack the release folder and run `powershell -ExecutionPolicy Bypass -File scripts\install.ps1` (or run `target\release\zeroframe.exe` directly — portable, no install).
2. Open **ZEROFRAME** from the application menu or run `~/.local/bin/zeroframe-launch`.
3. Choose **Models** to configure a provider. Select the game folder in the file panel before asking the agent to edit anything.
4. Choose **Prototype**, **Level design**, **Playtest** or **Performance**. Each button adds an editable draft. Review it before sending.

The opening artwork features the red-scarfed Ghost Relay courier. Click it to
cycle through four scenes. Open **All Skills** and choose **Game Dev** to
browse the 26 included workflows — search `blender` for rigging, animation
and export, or `blender-3d-modeling` for procedural geometry with Python. Use
**Auto**, **Pin** or **Off** to control what goes into the model prompt. The
workflows use your installed engines and tools.

## The 26 game-dev workflows

| Area | Workflows |
|---|---|
| **Prototyping** | `game-prototype` · `game-feel` · `bevy-game-loop` |
| **Level & world** | `level-design` · `3d-level-regression` · `3d-asset-import` |
| **Playtesting** | `godot-game-playtest` · `unity-game-playtest` · `unreal-playtest` · `game-playtest` · `playwright-web-build-check` |
| **Performance** | `game-performance-capture` · `physics-collision` · `camera-systems` |
| **Art & Blender** | `blender` · `blender-3d-modeling` · `animation-rigging` · `shader-effects` |
| **Systems** | `enemy-ai` · `game-audio` · `game-economy` · `multiplayer-netcode` · `save-migration` · `game-ui-accessibility` |
| **Shipping** | `game-release` |

Every workflow is an editable `SKILL.md` — project-specific ones live in
`.agents/skills/<name>/SKILL.md` inside the game folder.

## MCP bridges

| Helper | What it drives |
|---|---|
| `zeroframe-gamedev` | Curated game-dev MCP: engine workflows + CC0 Poly Haven assets |
| `zeroframe-unity` | Unity Editor bridge — project inspection, C# scaffolding, live commands |
| `zeroframe-blender` | Headless Blender — run Python, summarize `.blend` scenes, render thumbnails |

## How it fits together

```
crates/
  harness-core/   agent loop · providers · key pools · MCP · sessions ·
                  skills · channels · cron · memory · engine client
  harness-app/    egui shell: chat · editor · terminal · preview engine ·
                  planner · kanban · model factory · theme system
```

The game agent runs as an `aura sidecar` child process, so nothing blocks the
UI thread. The preview engine detects what a project produced — web, Android
or game — and turns it into a picture the model can read.

## Local data

ZEROFRAME stores its own configuration under `~/.config/zeroframe`, desktop
sessions under `~/.local/share/zeroframe/sessions`, and preview captures under
`~/.local/share/zeroframe/preview-captures` by default. The installer
refreshes `~/.local/share/zeroframe/skills`. Keep project-specific workflows
in `.agents/skills/<name>/SKILL.md` in the game folder.

The app can reuse Aura provider credentials, CLI sessions, MCP integrations
and shared agent memory. Full Access is the default. Shell commands, file
edits and command plugins run immediately. Use `/perms confirm` to review
changes or `/perms readonly` to block these tools.

## Development

Run `cargo run --locked --bin zeroframe` from this checkout. The standard
gates:

```bash
cargo test --workspace --locked -- --test-threads=1
cargo clippy --workspace --all-targets
```

Several tests start local servers; tests that need live providers or the Aura
engine are opt-in. Both gates are currently green: 282 tests, zero clippy
warnings.

## License and commercial use

ZEROFRAME is released under the [MIT License](LICENSE). You may use, modify,
distribute and sell copies of the software, including in commercial products,
subject to the licence terms.

For teams that want implementation help, private builds, onboarding, or custom
workflow development, contact the maintainer for a paid Studio engagement.
Payment requests and invoices can be handled through Payoneer where available;
commercial terms are agreed directly before work begins.
