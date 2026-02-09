# Configuration

Rustclaw reads configuration from JSON files and environment variables.

## File Locations

- `./.rustclaw/config.json`
- `~/.rustclaw/config.json`

## Precedence

1. CLI `--config`
2. Environment `RUSTCLAW_*`
3. Local config
4. Home config

## Example

```
{
  "agents": {
    "defaults": {
      "workspace": "~/.rustclaw/workspace",
      "model": "gpt-4o-mini",
      "maxTokens": 8192,
      "temperature": 0.7,
      "maxToolIterations": 20
    }
  },
  "providers": {
    "openai": { "apiKey": "..." },
    "anthropic": { "apiKey": "..." },
    "openrouter": { "apiKey": "..." },
    "vllm": { "apiBase": "http://localhost:8000" }
  },
  "channels": {
    "telegram": { "enabled": true, "token": "..." },
    "discord": { "enabled": true, "token": "..." },
    "whatsapp": { "enabled": true, "bridgeUrl": "ws://localhost:3001" }
  },
  "tools": {
    "restrictToWorkspace": true,
    "exec": { "timeout": 60 },
    "web": { "search": { "apiKey": "...", "maxResults": 5 } }
  }
}
```

## Environment Variables

- `RUSTCLAW_CONFIG` points to a config file
- `RUSTCLAW_CONFIG_JSON` can supply a full JSON config
- Nested config uses `RUSTCLAW_*` with `__` separators
