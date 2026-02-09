# Prompt-First CLI

Goal: run a one-shot instruction without subcommands.

```
$ rustclaw "order the current directory"
```

With a system profile:
```
$ rustclaw "analyze recent WhatsApp messages" --system-profile=./system.prompt.md
```

Notes:
- One command
- No subcommand required
- Optional system profile
