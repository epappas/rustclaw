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

## Notes

- MCP tools become available like native tools.
- If a server fails to start, tools from that server are skipped.
