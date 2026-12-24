# ZEROFRAME

**AURA SPECOPS V · Game Dev edition**

ZEROFRAME is a native Rust desktop workspace based on Aura Harness. It brings chat, an editor, a terminal, planning, previews and game development workflows into one app.

![ZEROFRAME game development launcher with the Ghost Relay courier and plugins panel](assets/launcher.png)

![Unified Channels Hub showing Telegram setup and MCP plugins](assets/channels.png)

## Start a project

1. Linux: run `./scripts/install.sh` with Rust, Cargo, a C compiler, pkg-config and OpenSSL development files installed. The desktop app uses X11 or XWayland. Python 3 runs the optional game tools.
   Windows: unpack the release folder and run `powershell -ExecutionPolicy Bypass -File scripts\install.ps1` (or run `target\release\zeroframe.exe` directly — portable, no install).
2. Open **ZEROFRAME** from the application menu or run `~/.local/bin/zeroframe-launch`.
3. Choose **Models** to configure a provider. Select the game folder in the file panel before asking the agent to edit anything.
4. Choose **Prototype**, **Level design**, **Playtest** or **Performance**. Each button adds an editable draft. Review it before sending.

The opening artwork features the red-scarfed Ghost Relay courier. Click it to cycle through four scenes. Open **All Skills** and choose **Game Dev** to browse the 26 included workflows. Search for `blender` for rigging, animation and export, or `blender-3d-modeling` for procedural geometry with Python. Use **Auto**, **Pin** or **Off** to control what goes into the model prompt. The workflows use your installed engines and tools.

## Local data

ZEROFRAME stores its own configuration under `~/.config/zeroframe` and desktop sessions under `~/.local/share/zeroframe/sessions` by default. The installer refreshes `~/.local/share/zeroframe/skills`. Keep project-specific workflows in `.agents/skills/<name>/SKILL.md` in the game folder.

The app can reuse Aura provider credentials, CLI sessions, MCP integrations and shared agent memory. Full Access is the default. Shell commands, file edits and command plugins run immediately. Use `/perms confirm` to review changes or `/perms readonly` to block these tools.

## Development

Run `cargo run --locked --bin zeroframe` from this checkout. Run `cargo test --workspace --locked -- --test-threads=1` for the standard suite. Several tests start local servers. Tests that need live providers or the Aura engine are opt-in.

## License and commercial use

ZEROFRAME is released under the [MIT License](LICENSE). You may use, modify,
distribute and sell copies of the software, including in commercial products,
subject to the licence terms.

For teams that want implementation help, private builds, onboarding, or custom
workflow development, contact the maintainer for a paid Studio engagement.
Payment requests and invoices can be handled through Payoneer where available;
commercial terms are agreed directly before work begins.
