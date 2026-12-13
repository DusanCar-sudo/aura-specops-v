---
name: game-release
description: "Package a reproducible game build and run release smoke checks."
---

# Game Release

1. Record revision, engine version, target, build profile and required assets. Check licenses, debug flags and development endpoints. Keep local saves and credentials outside the output.
2. Build into a fresh staging folder. Run from that folder with a clean profile and no editor. Complete a loop, save, quit, relaunch and load.
3. Check controller input and missing-file logs. Produce a manifest, checksum, launch steps and known issues. Keep the package local until distribution is authorized.
