---
name: camera-systems
description: "Implement a follow camera with collision avoidance and stable framing."
---

# Camera Systems

1. Identify the tracked anchor, update phase and screen-safe region. Use a dead zone and time-based damping. Snap on teleport and reset smoothing state on respawn.
2. For third person, sweep from target to desired camera position, retract on obstruction and extend gradually when clear. Check near-plane clipping.
3. Play through a corner, narrow door, steep slope and rapid turn. Capture jitter and target occlusion at different frame rates.
