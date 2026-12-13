---
name: level-design
description: "Block out and tune a level with readable paths and reliable checkpoints."
---

# Level Design

1. Measure walk speed, stopping distance, jump envelope and camera width in world units. Draw a route with an introduction, safe rehearsal, challenge and recovery point.
2. Greybox collisions before decoration. Place landmarks at choices. Put respawns on safe surfaces facing the next goal and validate that shortcuts cannot bypass required triggers.
3. Record a novice route, a fast route and a fall at every checkpoint. Report traversal times, missed cues and any soft locks.
