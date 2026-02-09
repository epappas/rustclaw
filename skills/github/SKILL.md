---
name: github
description: Work with GitHub repositories using git and the web tools.
metadata: '{"requires": {"bins": ["git"]}}'
---

# GitHub

Use this skill to inspect repositories, check status, and review changes.

Guidelines:
- Prefer `rg` for searching code.
- Use `git status`, `git diff`, and `git log` for local changes.
- Use `web_search` and `web_fetch` when you need external context.

Examples:
```
rg -n "TODO" -S .
git status
git diff
```
