---
name: game-audio
description: "Design layered game audio, mixing, transitions and spatial feedback."
---

# Game Audio

1. Inventory events, choose a cue for each and route music, effects, dialogue and UI to separate buses. Set voice limits and avoid triggering continuous sounds every frame.
2. Crossfade loops at explicit state transitions. Prioritize important cues over ambience. Attach positional emitters to entities and release them on despawn.
3. Test dense scenes, pause, mute, repeated restart and headphones. Check peaks, audible clicks, growing voice counts and settings persistence.
