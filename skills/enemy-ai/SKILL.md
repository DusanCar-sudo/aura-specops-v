---
name: enemy-ai
description: "Design enemy state transitions, pathfinding and encounter readability."
---

# Enemy Ai

1. Define a small state graph with entry actions, exit conditions, cooldowns and interruption rules. Make transitions observable in a debug overlay.
2. Separate perception, decision and navigation. Stagger expensive queries. Handle missing paths, blocked goals and target loss with a timed fallback.
3. Replay seeded encounters with an unreachable goal, interrupted animation and reset. Confirm the agent recovers without oscillating or leaking tasks.
