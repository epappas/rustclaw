# Tools

Rustclaw exposes tools to the model via a JSON schema interface.

## Built-in Tools

- `read_file` read a file from disk
- `write_file` write content to a file
- `edit_file` edit a file by replacing content
- `list_dir` list directory contents
- `exec` run shell commands
- `web_search` search the web via Brave
- `web_fetch` fetch a URL and extract readable content
- `cron` schedule recurring jobs
- `message` send outbound messages to channels
- `spawn` create a background subagent

## Tool Safety

- Tools can be restricted to the workspace
- URL fetch validates scheme and domain
- Shell tool can be time-limited

## Adding Tools

Tools are registered in `ToolRegistry` at startup. To add a new tool, implement the `Tool` trait and register it in the agent loop.
