# Safety

Rustclaw is designed to run locally with explicit user control. This document outlines safety boundaries and best practices.

## Threat Model

- Leaked API keys and tokens
- Prompt injection via web content
- Accidental destructive commands

## Boundaries

- Tools can be restricted to the workspace with `tools.restrictToWorkspace`
- Web fetch validates URLs and limits redirects
- Shell commands can be time-limited

## Secrets

- Store API keys in `~/.rustclaw/config.json` or environment variables
- Do not commit secrets to git

## Operations

- Run the WhatsApp bridge only on trusted machines
- Do not expose the bridge port publicly
- Use least-privilege API keys when possible

## Incident Response

See `SECURITY.md` for reporting details.
