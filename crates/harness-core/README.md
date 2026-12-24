# harness-core

The head of ZEROFRAME: everything the agent *does*, with no UI. One crate,
no display server required — most of the workspace's tests live here.

## Modules

| Module | Role |
|---|---|
| `agent` | Conversation loop, streaming, retries, model fallback, tool dispatch |
| `api` | OpenAI-compatible client, schema sanitizing for picky providers |
| `keypool` | Credential pools with rotation, cooldowns and failure classification |
| `models` | Provider catalog, plans, capabilities (vision, tool use) |
| `mcp` | MCP client + catalog; auto-detects game-dev servers in a workspace |
| `skills` | SKILL.md loading, automatic lookup, pinning, protected write roots |
| `session` | Desktop session store and resume |
| `channels` | Telegram, Discord, Slack, WhatsApp, iMessage, Signal, Matrix, Teams, email |
| `cron` | Scheduled jobs with local-time schedules |
| `memory` | Persistent agent memory |
| `engine` | Client for the `aura sidecar` game-agent child process |
| `attach` | File + image attachments into prompt context |
| `images` | Image generation & editing (local SDXS, Gemini, OpenAI, custom) |
| `targets` | Execution targets (local, sandboxed, SSH, remote) + permission presets |
| `catalog` | Curated MCP/plugin catalog with semantic search |
| `builtins`, `cmdtool` | Builtin and command-line tools |

## Testing

```bash
cargo test -p harness-core --lib --locked
```

Tests that touch environment variables serialize through `env_lock` so the
parallel suite stays deterministic.
