---
name: game-feel
description: "Tune movement, jump buffering, impact feedback and controller feel."
---

# Game Feel

1. Capture input, velocity and contact flags at simulation ticks on a fixed route. Measure time to speed, stop distance and jump apex before changes.
2. Separate input buffering from coyote time. Consume a queued jump once. Keep camera shake and hit feedback cosmetic with a reduced-motion option.
3. Repeat at 30, 60 and 120 render frames per second and compare distance, apex and latency. Test a held button across respawn.
