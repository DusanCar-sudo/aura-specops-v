---
name: physics-collision
description: "Diagnose rigid body tunnelling, collision masks, slopes and fast motion."
---

# Physics Collision

1. Reduce the problem to two colliders. Capture shapes, world scale, layers, relative speed and fixed timestep. Compare travel per tick with the thinnest obstacle.
2. Check transform ownership and trigger masks before changing solver settings. Apply forces on physics ticks. Use sweeps or continuous detection only for fast movers.
3. Repeat at maximum speed, grazing angles and low display rates. Assert contact count, penetration tolerance and stable resting state.
