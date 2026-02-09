# MCP Tools

Configure an MCP server in your config file:

```json
{
  "tools": {
    "mcp": {
      "servers": [
        {
          "name": "local-mcp",
          "command": "mcp-server",
          "args": ["--stdio"],
          "enabled": true
        }
      ]
    }
  }
}
```

Run a prompt and let Rustclaw use MCP tools:

```bash
rustclaw "use the MCP tools to list my recent tasks and summarize them"
```

Browse MCP skills (generated at runtime):

```bash
cat .rustclaw/skills/mcp-local-mcp/SKILL.md
```
