---
name: animation-rigging
description: "Fix rig import, animation blending, root motion and foot sliding."
---

# Animation Rigging

1. Inspect rest pose, bone axes, scale and root tracks. Assign translation to either the controller or the clip for each state. Compare displacement to stride length.
2. Blend locomotion from actual speed. Align gait phases and limit contact corrections to planted feet. Keep transitions interruptible at defined markers.
3. Capture idle to sprint, sharp turns, landing and slopes. Measure foot drift against ground marks and confirm events fire once on loops.
