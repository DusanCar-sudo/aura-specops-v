---
name: unreal-playtest
description: "Build and playtest Unreal Engine maps and packaged projects."
---

# Unreal Playtest

1. Read the uproject, engine association, module targets, startup map and enabled plugins. Locate the matching editor and build tools. Keep generated files outside source control.
2. Build the editor target and run the smallest relevant automation test on a test map. Capture logs for missing assets, Blueprint compilation and map load failures.
3. Check the packaged build from a clean folder. Verify spawning, movement, level transition and restart. Record the map, engine version, command and exit status.
