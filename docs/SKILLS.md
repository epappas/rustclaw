# Skills

Skills are instruction bundles used by the agent to handle specialized tasks.

## Built-in Skills

Built-ins live in `skills/` and are loaded automatically.

## User Skills

Place your skills in:
`~/.rustclaw/workspace/skills/<skill-name>/SKILL.md`

## Frontmatter

```
---
name: my-skill
description: What this skill does
metadata: '{"requires": {"bins": ["git"], "env": ["GITHUB_TOKEN"]}}'
---
```

If requirements are missing, the skill is marked unavailable.

## Executable Skills

Skills can be executable by setting:

```
metadata: '{"kind":"executable","goal":"...","success":"...","inputs":[...],"steps":[...]}'
```

Steps can call tools or other executable skills. Use the `run_skill` tool to execute them.
