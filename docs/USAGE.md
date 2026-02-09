# Usage

## CLI Commands

- `rustclaw onboard` initializes config and workspace
- `rustclaw agent` runs interactive chat
- `rustclaw agent -m "..."` runs a single message
- `rustclaw "..."` runs a single message without subcommands
- `rustclaw gateway` runs the message bus + channels
- `rustclaw status` shows config and provider status
- `rustclaw channels status` shows enabled channels
- `rustclaw channels login` starts the WhatsApp bridge
- `rustclaw cron` manages scheduled jobs

## Example Session

```
$ rustclaw agent
You: summarize the latest project notes
Rustclaw: Here is a brief summary...

You: spawn a subagent to scan the repo for TODOs
Rustclaw: Subagent started. I will notify you when it completes.
```

## Prompt-First CLI

```
rustclaw "order the current directory"
```

With a system profile:
```
rustclaw "analyze recent WhatsApp messages" --system-profile=./system.prompt.md
```

## Plan Mode

Dry-run planning without tool execution:
```
rustclaw --plan "order the current directory"
```

Approve by re-running without `--plan`.

## Core Tools

Common building-block tools:
- `http_request`
- `json_query`
- `workspace_search`
- `memory_read`
- `memory_append`
- `memory_facts_read`
- `memory_facts_append`
- `memory_policies_read`
- `memory_policies_append`
- `memory_soul_read`
- `memory_soul_append`
- `time_now`
- `bash`
- `python`
- `pip`
- `uv`
- `ansible`
- `nmap`
- `docker`
- `systemd`
- `grpc`
- `tcp`
- `udp`
- `markdown_write`
- `markdown_parse`

## MCP Tools

Tools can be loaded from MCP servers configured in `tools.mcp.servers`.
See `docs/MCP.md` for details.

MCP servers also generate a skill entry under `.rustclaw/skills/mcp-<server>/SKILL.md` for discovery.

## Scheduling

```
rustclaw cron add -n "daily-summary" -m "Summarize todays notes" --cron "0 9 * * *"
```

## Executable Skills

```
rustclaw agent
You: run_skill name=repo-audit inputs.path=.
```

## Configuration Precedence

1. CLI `--config`
2. Environment `RUSTCLAW_*`
3. `./.rustclaw/config.json`
4. `~/.rustclaw/config.json`

## Environment Variables

- `RUSTCLAW_CONFIG` points to a config file
- `RUSTCLAW_CONFIG_JSON` accepts full JSON configuration
