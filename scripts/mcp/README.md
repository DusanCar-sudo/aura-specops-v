# ZEROFRAME MCP helpers

Standalone stdio MCP servers (JSON-RPC 2.0, Python stdlib only — no pip
installs). The installers copy them beside the binary; any MCP client can
speak to them directly.

| Script | Installed as | Tools |
|---|---|---|
| `aura_gamedev_mcp.py` | `zeroframe-gamedev` | Curated game-dev workflows + CC0 Poly Haven asset search |
| `aura_unity_mcp.py` | `zeroframe-unity` | Unity project inspection, C# scaffolding, live Editor bridge (ports 6400/8090) |
| `aura_blender_mcp.py` | `zeroframe-blender` | `blender_check` · `blender_run_script` · `blender_scene_summary` · `blender_render_thumbnail` |

## Blender helper

Drives `blender --background` headlessly. It scrubs `PYTHONHOME`/`PYTHONPATH`
from the child environment and puts system paths first, because agent
toolchains routinely export a venv that hijacks Blender's embedded Python
toward an incomplete stdlib. Script runs are wrapped so failures surface as
`AGENT_SCRIPT_FAILED` instead of Blender exiting 0 silently.

```bash
# smoke test by hand
echo '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | python3 aura_blender_mcp.py
```

All helpers: never echo environment variables or secrets; hard timeouts on
every subprocess call.
