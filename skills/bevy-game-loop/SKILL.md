---
name: bevy-game-loop
description: "Implement a deterministic Bevy game loop with ECS scheduling."
---

# Bevy Game Loop

1. Read Cargo.lock and existing schedules before selecting APIs. Identify resources, components and state transitions. Keep input sampling separate from fixed simulation.
2. Order dependent systems explicitly. Scope entities to the active state and clear timers on exit. Build a minimal headless App with controlled time for logic tests.
3. Step through spawn, pause, outcome and retry. Assert counts and score after two rounds, then verify rendering with the normal plugin set.
