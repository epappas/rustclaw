# Subagents

Subagents are background workers spawned by the main agent.

## Behavior

- Run with a limited tool set
- Cannot message users directly
- Cannot spawn other subagents
- Send results back to the main agent

## Use Cases

- Long-running analysis
- Background search and summarization
- Parallel exploration of code or data
