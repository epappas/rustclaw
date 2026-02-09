---
name: tmux
description: Use tmux for persistent shell sessions.
metadata: '{"requires": {"bins": ["tmux"]}}'
---

# tmux

Use tmux to create persistent shell sessions for long-running tasks.

Examples:
```
tmux new -s rustclaw
# run long task
# detach with Ctrl-b then d

tmux ls

tmux attach -t rustclaw
```
