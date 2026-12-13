---
name: save-migration
description: "Version save games and migrate old progress without data loss."
---

# Save Migration

1. Work with fixture copies. Define version, required fields and defaults. Keep stable identifiers separate from display names. Reject future versions without writing.
2. Implement migration one version at a time. Validate the new state before writing a temporary file, then atomically replace the destination with a recoverable prior copy.
3. Round-trip a fresh save and the oldest supported fixture. Test truncated data, low disk space and repeated load. Compare unlocks, inventory and checkpoint.
