---
name: shader-effects
description: "Build and debug real-time shaders and visual effects within GPU budgets."
---

# Shader Effects

1. Start from an unlit material and inspect texture color space, normals, UVs and depth. Add one effect pass at a time. Keep intensities and timing adjustable.
2. Check alpha ordering, overdraw, HDR clipping and shadow behavior. Add a low-cost fallback and respect reduced flash preferences.
3. Capture the same camera at two quality levels on target hardware. Compare GPU time against baseline and inspect silhouettes in bright and dark scenes.
