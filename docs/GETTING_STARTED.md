# Getting Started

This guide gets you from zero to a working Rustclaw session.

## Prerequisites

- Rust toolchain (stable)
- Node.js >= 20 (only if you use WhatsApp)

## Build

```
cargo build --release
```

## Initialize

```
./target/release/rustclaw onboard
```

This creates:
- `~/.rustclaw/config.json`
- `~/.rustclaw/workspace/`

## Add a Provider Key

Edit `~/.rustclaw/config.json`:
```
{
  "providers": {
    "openai": { "apiKey": "YOUR_KEY" }
  }
}
```

## Run an Interactive Session

```
./target/release/rustclaw agent
```

## Prompt-First CLI

```
./target/release/rustclaw "order the current directory"
```

With a system profile:
```
./target/release/rustclaw "analyze recent WhatsApp messages" --system-profile=./system.prompt.md
```

## Plan Mode

```
./target/release/rustclaw --plan "order the current directory"
```

## Run the Gateway

```
./target/release/rustclaw gateway --port 18790
```

## WhatsApp Bridge (Optional)

```
./target/release/rustclaw channels login
```

## Verify

```
./target/release/rustclaw status
```
