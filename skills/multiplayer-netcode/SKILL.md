---
name: multiplayer-netcode
description: "Test multiplayer replication, prediction, latency and reconnect behavior."
---

# Multiplayer Netcode

1. Identify the authority for each state field and define tick numbering, command sequence and snapshot frequency. Keep visual interpolation separate from authoritative simulation.
2. Run two clients against a local server. Simulate latency, jitter, packet loss and reordering. Trace input sequence through acknowledgement, reconciliation and render.
3. Assert no duplicate rewards or actors on reconnect. Compare final positions and tick hashes. Report maximum correction distance and network conditions.
