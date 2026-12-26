# ZEROFRAME

**AURA SPECOPS V · Game Dev edition**

ZEROFRAME is a native Rust desktop workspace based on Aura Harness. It brings chat, an editor, a terminal, planning, previews and game development workflows into one app.

![ZEROFRAME game development launcher with the Ghost Relay courier and plugins panel](assets/launcher.png)

![Unified Channels Hub showing Telegram setup and MCP plugins](assets/channels.png)

## Start a project

1. Run `./scripts/install.sh` on Linux with Rust, Cargo, a C compiler, pkg-config and OpenSSL development files installed. The desktop app uses X11 or XWayland. Python 3 runs the optional game tools.
2. Open **ZEROFRAME** from the application menu or run `~/.local/bin/zeroframe-launch`.
3. Choose **Models** to configure a provider. Select the game folder in the file panel before asking the agent to edit anything.
4. Choose **Prototype**, **Level design**, **Playtest** or **Performance**. Each button adds an editable draft. Review it before sending.

The opening artwork features the red-scarfed Ghost Relay courier. Click it to cycle through four scenes. Open **All Skills** and choose **Game Dev** to browse the 26 included workflows. Search for `blender` for rigging, animation and export, or `blender-3d-modeling` for procedural geometry with Python. Use **Auto**, **Pin** or **Off** to control what goes into the model prompt. The workflows use your installed engines and tools.

## Local data

ZEROFRAME stores its own configuration under `~/.config/zeroframe` and desktop sessions under `~/.local/share/zeroframe/sessions` by default. The installer refreshes `~/.local/share/zeroframe/skills`. Keep project-specific workflows in `.agents/skills/<name>/SKILL.md` in the game folder.

The app can reuse Aura provider credentials, CLI sessions, MCP integrations and shared agent memory. Full Access is the default. Shell commands, file edits and command plugins run immediately. Use `/perms confirm` to review changes or `/perms readonly` to block these tools.

## Development

Run `cargo run --locked --bin zeroframe` from this checkout. Run `cargo test --workspace --locked -- --test-threads=1` for the standard suite. Several tests start local servers. Tests that need live providers or the Aura engine are opt-in.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
cargo test --workspace --locked -- --test-threads=1
```

## Architecture

The Cargo workspace is split into two crates:

| Crate | Purpose |
|---|---|
| `crates/harness-core` | GUI-free core: agent loop, model providers, routing targets, config, key pool, MCP, sessions, memory, skills, cron, voice, and tools |
| `crates/harness-app` | Native Rust desktop UI (`egui`/`eframe`): chat, editor, terminal, planner, previews, channels hub, and launcher |

### Configuration & API keys

Copy `.env.example` to `.env` (or configure providers in **Models** inside the app). Local backends (`OLLAMA_BASE_URL`, `LMSTUDIO_BASE_URL`) work without an API key.

### Note on `package.json`

The root `package.json` contains `@codepawlhq/crucible` as a companion CLI/tooling dependency alongside the Rust workspace. It is not required to compile or run the `zeroframe` Rust binary.

### CI & Containers

- `.github/workflows/ci.yml` runs `cargo fmt --check`, `cargo clippy`, `cargo test --workspace --locked`, and `rustsec/audit-check` on pushes and PRs.
- `.github/dependabot.yml` tracks weekly updates for Cargo, npm, and GitHub Actions.
- `Dockerfile` provides a reproducible Linux build/test environment with the required X11/Wayland/OpenSSL system libraries.
