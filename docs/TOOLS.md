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
- `run_skill` execute an executable skill
- `http_request` perform HTTP requests
- `json_query` query JSON with JSONPath
- `workspace_search` search files in the workspace
- `memory_read` read memory
- `memory_append` append memory
- `memory_facts_read` read FACTS.md
- `memory_facts_append` append facts
- `memory_policies_read` read POLICIES.md
- `memory_policies_append` append policies
- `memory_soul_read` read SOUL.md
- `memory_soul_append` append soul definition
- `time_now` return the current time
- `bash` run a bash command
- `python` run Python code
- `pip` run pip via python -m pip
- `uv` run uv with args
- `ansible` run ansible with args
- `nmap` run nmap with args
- `docker` run docker with args
- `docker_compose` run docker compose with auto-detection
- `systemd` run systemctl for a unit
- `grpc` call gRPC endpoints via grpcurl
- `tcp` send TCP messages
- `udp` send UDP messages
- `markdown_write` create markdown
- `markdown_parse` parse markdown into headings/links/text

## Tool Safety

- Tools can be restricted to the workspace
- URL fetch validates scheme and domain
- Shell tool can be time-limited

## Adding Tools

Tools are registered in `ToolRegistry` at startup. To add a new tool, implement the `Tool` trait and register it in the agent loop.
