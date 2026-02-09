# MCP Integration

Rustclaw can load tools from MCP servers.

## Config

Add MCP servers under `tools.mcp.servers` in config:

```
{
  "tools": {
    "mcp": {
      "servers": [
        {
          "name": "my-server",
          "command": "mcp-server",
          "args": ["--stdio"],
          "env": {"API_KEY": "..."},
          "enabled": true
        }
      ]
    }
  }
}
```

Each server is launched on demand by Rustclaw and tools are registered dynamically.

## Use MCP Tools

Once configured, you can invoke MCP tools directly by name:

```
rustclaw "use the MCP tools to list my active tasks"
```

## MCP Skills

Rustclaw generates a skill entry for each MCP server under `.rustclaw/skills/`:

```
.rustclaw/skills/mcp-<server>/SKILL.md
```

The skill lists the tools and their input schemas for high-level discovery.

## Notes

- MCP tools become available like native tools.
- If a server fails to start, tools from that server are skipped.
- Rustclaw also generates a skill entry for each MCP server (`mcp-<server>`), listing its tools for high-level discovery.
