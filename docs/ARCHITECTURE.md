# Architecture

Rustclaw is a multi-crate Rust workspace with a core library and a CLI.

## Components

- `rustclaw-core`
  - Agent loop and tool system
  - Providers and model routing
  - Session store
  - Channels (Telegram, Discord, WhatsApp)
  - Cron scheduler and heartbeat

- `rustclaw-cli`
  - CLI orchestration and gateway entrypoints
  - Workspace and config initialization

## Data Flow

1. Channel or CLI produces an inbound message
2. `MessageBus` queues inbound/outbound events
3. `AgentLoop` builds context and calls the provider
4. Tool calls are executed and appended to context
5. Final output is published to outbound bus

## Storage

- Config: `~/.rustclaw/config.json`
- Workspace: `~/.rustclaw/workspace/`
- Sessions: `~/.rustclaw/sessions/*.jsonl`
- Cron jobs: `~/.rustclaw/cron/jobs.json`

## Extensibility

- Tools are registered dynamically in `ToolRegistry`
- Skills are loaded from built-in and user directories
- Subagents are managed by `SubagentManager`

## Constraints

- Chinese tech providers and channels are intentionally excluded
