---
name: game-prototype
description: "Turn a game concept into a playable prototype with a complete loop."
---

# Game Prototype

1. Find the entry point, input map and build command. Choose one player verb, one obstacle and a measurable win condition. Sketch the states ready, playing, success, failure and retry.
2. Implement with placeholders in the smallest scene. Keep simulation independent of rendering. Expose movement speed and difficulty as named parameters.
3. Play from launch through a win and a loss. Restart twice and check that timers, entities and score reset. Return the run command, controls and remaining placeholder assets.
