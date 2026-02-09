# AGENTS.md

This file describes how autonomous or semi-autonomous agents should work in this repository.

## Project Overview

Rustclaw is a Rust multi-crate workspace. The core logic lives in `crates/rustclaw-core`, and the CLI lives in `crates/rustclaw-cli`. The project also ships a local WhatsApp bridge in `bridge/`.

## Repository Layout

- `crates/rustclaw-core/` core runtime, providers, tools, channels, sessions, cron
- `crates/rustclaw-cli/` CLI entrypoints and orchestration
- `bridge/` Node WhatsApp bridge (optional, local)
- `skills/` built-in skills bundled with the repo
- `docs/` documentation

## Environment and Build

- Rust stable toolchain
- Node.js >= 20 (only for WhatsApp bridge)

Common commands:
```
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all
```

## Agent Operating Rules

1. **Be correct before fast.** Prefer safe, minimal changes over risky refactors.
2. **No hidden work.** If you can’t run a command, say so and explain why.
3. **No placeholder code.** Only commit working, compilable code.
4. **Avoid unrelated changes.** Touch only files relevant to the task.
5. **Respect policy.** Chinese tech providers and channels are intentionally excluded.

## Coding Conventions

- Rust 2021 edition
- Prefer explicit errors over panics
- Keep APIs small and focused
- Favor composition over inheritance
- Avoid unsafe unless absolutely required

## Testing Expectations

- Update or add tests for behavioral changes
- `cargo test` must pass
- Do not introduce new warnings

## Documentation Expectations

- Update `README.md` and relevant docs in `docs/` for any user-facing changes
- Update `SECURITY.md` for security-related changes

## Tooling and External Services

- Web search uses Brave API key (`BRAVE_API_KEY`)
- Providers require API keys in config or env
- WhatsApp bridge runs locally and must not be exposed publicly

## Subagents and Skills

- Subagents are allowed for parallel tasks, but must report back clearly
- Skills are extendible; add new built-in skills under `skills/`
- User skills live under `~/.rustclaw/workspace/skills/`

## Review Checklist for Agents

- Code compiles
- Tests pass
- No new warnings
- Docs updated if behavior changed
- Policy constraints respected
