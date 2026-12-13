---
name: threejs-rendering
description: "Optimize Three.js rendering, asset lifetime and browser resizing."
---

# Threejs Rendering

1. Inspect the scene graph, renderer pixel ratio, camera aspect, render loop and loader lifecycle. Measure calls, triangles and texture counts after warmup.
2. Use a single animation loop. Cap pixel ratio on constrained devices. Update projection on resize and dispose owned buffers, textures and materials when unloading.
3. Resize, switch tabs and reload the level five times. Compare renderer memory counts, time per frame and console errors. Capture the same viewpoint before and after.
