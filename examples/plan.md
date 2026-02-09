# Plan Mode

Goal: get a plan before execution.

```
$ rustclaw --plan "order the current directory"
Plan mode: no tools were executed.
...
Proposed tool calls:
1. list_dir {"path":"."}
2. ...
Reply with APPROVE to proceed (run again without --plan).
```
