# Agent Behavior

This document explains how the Rustclaw agent works and how it uses tools, skills, and subagents.

## Context Assembly

The agent builds a system prompt with:
- Identity and runtime metadata
- Workspace bootstrap files (`AGENTS.md`, `SOUL.md`, `USER.md`, `TOOLS.md`, `IDENTITY.md`)
- Memory (`memory/SOUL.md`, `memory/MEMORY.md`, `memory/FACTS.md`, `memory/POLICIES.md`, and daily notes)
- Skills summary and any active skills

## Tool Execution

Tools are described to the model as JSON schemas. The agent:
1. Sends a request to the model with tool definitions
2. Executes tool calls returned by the model
3. Appends tool results back into the conversation
4. Repeats until no tool calls are requested or the iteration limit is reached

## Subagents

Subagents are lightweight workers:
- They have a limited toolset (no message tool, no spawn tool)
- They cannot access the main conversation history
- They report results back to the main agent via the bus

## Skills

Skills are instruction bundles loaded from:
- Built-in `skills/`
- User skills under `~/.rustclaw/workspace/skills/`

Skills can declare requirements in frontmatter. If requirements are missing, the skill is listed as unavailable.

## Safety Controls

- `tools.restrictToWorkspace` can restrict file access to the workspace
- Web fetch validates URLs and limits redirects
- Shell tool can be configured with timeouts
