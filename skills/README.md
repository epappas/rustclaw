# Rustclaw Skills

This directory contains built-in skills that extend Rustclaw's capabilities.

Skills are instruction bundles. Some are executable and can be run with the `run_skill` tool.

Built-ins:
- `cron`
- `github`
- `summarize`
- `tmux`
- `weather`
- `web`
- `repo-audit` (executable)

To add your own skills:
1. Create a folder under `skills/` or `~/.rustclaw/workspace/skills/`.
2. Add a `SKILL.md` with frontmatter and instructions.
3. For executable skills, include `metadata.kind = executable` with steps.
