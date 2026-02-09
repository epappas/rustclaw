# Rustclaw

Rustclaw is a personal AI assistant built in Rust. It provides multi-provider LLM support, tool use, subagents, scheduling, and chat channels in a single workspace.

## Quick Start

```
cargo build --release
./target/release/rustclaw onboard
./target/release/rustclaw agent
```

## Prompt-First CLI

Run a one-shot prompt without subcommands:
```
rustclaw "order the current directory"
```

Inject a system profile:
```
rustclaw "analyze recent WhatsApp messages" --system-profile=./system.prompt.md
```

Plan mode (dry-run):
```
rustclaw --plan "order the current directory"
```

## Documentation

- `docs/GETTING_STARTED.md`
- `docs/USAGE.md`
- `docs/ARCHITECTURE.md`
- `docs/AGENT.md`
- `docs/CONFIGURATION.md`
- `docs/CHANNELS.md`
- `docs/TOOLS.md`
- `docs/SKILLS.md`
- `docs/SUBAGENTS.md`
- `docs/SAFETY.md`
- `docs/TROUBLESHOOTING.md`
- `docs/MCP.md`

## Features

- Providers: OpenAI, Anthropic, OpenRouter, vLLM
- Tools: file I/O, shell exec, web search and fetch, cron
- Subagents for parallel tasks
- Channels: Telegram, Discord, WhatsApp
- Skills: built-in and user-defined
- Config precedence: CLI > ENV > local > home

## Example Session

```
$ rustclaw agent
You: summarize today’s notes
Rustclaw: Here is a short summary...

You: spawn a subagent to scan the repo for TODOs
Rustclaw: Subagent started. I will notify you when it completes.
```

## WhatsApp Bridge

Start the local bridge:
```
rustclaw channels login
```

## Security

See `SECURITY.md` and `docs/SAFETY.md`.
