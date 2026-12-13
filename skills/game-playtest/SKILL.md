---
name: game-playtest
description: "Test a game loop including win, loss, restart and input regressions."
---

# Game Playtest

1. Record the build, scene, random seed, controller and starting save. Write a route with expected state after each input. Include one boundary input during a transition.
2. Run success and failure routes twice from a clean state. Check pause, resume, losing focus and restarting mid-action. Compare game state as well as frames.
3. File each defect with the shortest replay, expected and observed state, and a capture timestamp. Rerun the same replay after the fix.
