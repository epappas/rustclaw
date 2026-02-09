# Rustclaw Skills

This directory contains built-in skills that extend Rustclaw's capabilities.

Skills are lightweight instruction packs. They do not execute code by themselves.

To add your own skills:
1. Create a folder under `skills/` or `~/.rustclaw/workspace/skills/`.
2. Add a `SKILL.md` with frontmatter and instructions.
3. Reference the skill name in your request.

Skills can declare requirements in frontmatter using a JSON object in `metadata`:

```
---
name: example
description: Example skill.
metadata: '{"requires": {"bins": ["git"], "env": ["GITHUB_TOKEN"]}}'
---
```
