# harness-app

The ZEROFRAME desktop shell: an egui/eframe application that hosts
`harness-core`. One binary, `zeroframe`.

## Layout

| Path | Role |
|---|---|
| `src/lib.rs` | App state, session wiring, slash commands |
| `src/layout.rs` | Window layout: panes, tabs, inspector |
| `src/ui/chat.rs` | Conversation view, courier artwork |
| `src/ui/editor.rs` | Code editor — syntect highlighting incl. bundled GDScript + Godot scene syntax |
| `src/ui/preview.rs` | Preview tab: captures, history strip, Send to agent / Auto-send, compare view |
| `src/preview.rs` | Capture engine: web (headless Chromium), Android (adb), game windows (grim / xdotool+import / PrintWindow) |
| `src/engine_bridge.rs` | Worker thread in front of the `aura sidecar` child process |
| `src/ui/planner.rs` | Planning board |
| `src/ui/kanban.rs` | Kanban board |
| `src/ui/model_factory.rs` | Provider & key-pool management UI |
| `src/theme.rs` | Theme system |
| `assets/` | Editor syntax definitions + app artwork |

## Platform notes

- Linux: X11 or XWayland; game window capture via `grim` (Wayland) or
  `xdotool` + ImageMagick (X11), with `scrot`/`maim`/`ffmpeg` fallbacks.
- Windows: game window capture via a `PrintWindow` PowerShell helper with a
  full-screen `CopyFromScreen` fallback; install with `scripts/install.ps1`.
