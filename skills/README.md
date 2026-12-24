# ZEROFRAME game-dev workflows

26 editable skills that ship with ZEROFRAME and refresh into
`~/.local/share/zeroframe/skills` on install. Each one is a plain
`SKILL.md` — open it, change it, make it yours. Project-specific copies live
in `.agents/skills/<name>/SKILL.md` inside the game folder and win over the
bundled ones.

Every skill follows the same discipline: find the project's real entry
points and build commands, change one measurable thing at a time, verify by
running the game or its tests, and leave a repeatable command behind.

## The set

| Skill | Use it when |
|---|---|
| `game-prototype` | Turning a concept into a playable loop with a win and a loss |
| `game-feel` | Juicing an existing mechanic — impact, feedback, juice |
| `bevy-game-loop` | Bevy/ECS Rust projects: systems, schedules, state |
| `level-design` | Laying out a level with player path, beats and gating |
| `3d-level-regression` | Replayable input sequences that must keep passing |
| `3d-asset-import` | Getting models/textures into the engine cleanly |
| `godot-game-playtest` | Headless Godot import, InputMap smoke tests, evidence |
| `unity-game-playtest` | Unity play mode, C# iteration, editor bridge |
| `unreal-playtest` | UE projects: build, PIE, automate |
| `game-playtest` | Engine-agnostic playtest loop with checkpoints |
| `playwright-web-build-check` | Web builds: serve, drive, assert, screenshot |
| `game-performance-capture` | Frame-time capture with a fixed seed and camera |
| `physics-collision` | Tuning bodies, layers and collision response |
| `camera-systems` | Follow cams, framing, dead zones |
| `blender` | Blender interface, scenes, export pipeline |
| `blender-3d-modeling` | Procedural geometry with Python |
| `animation-rigging` | Skeletons, weights, animation controls |
| `shader-effects` | GLSL/HLSL effects that survive a bad GPU day |
| `enemy-ai` | Behavior trees, steering, utility AI |
| `game-audio` | Buses, layering, mix discipline |
| `game-economy` | Costs, rewards, sinks and faucets |
| `multiplayer-netcode` | Authoritative sim, rollback, interpolation |
| `save-migration` | Versioned saves that never strand a player |
| `game-ui-accessibility` | HUD/menus: scale, contrast, remapping |
| `game-release` | The shipping checklist: builds, metadata, tags |
| `threejs-rendering` | three.js r187 scenes: rendering, lighting, materials |

## Writing your own

Frontmatter is two fields — that's the whole contract:

```markdown
---
name: my-workflow
description: "What it does and when to reach for it."
---

1. Steps the agent follows.
2. One measurable change at a time.
3. Verify by running the game.
```

Zero code required. Anything you can teach in a page, the agent can follow.
