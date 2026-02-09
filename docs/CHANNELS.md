# Channels

Rustclaw supports:
- Telegram
- Discord
- WhatsApp (via local bridge)

## Telegram

Set in config:
```
"channels": { "telegram": { "enabled": true, "token": "..." } }
```

## Discord

Set in config:
```
"channels": { "discord": { "enabled": true, "token": "..." } }
```

## WhatsApp

Set in config:
```
"channels": { "whatsapp": { "enabled": true, "bridgeUrl": "ws://localhost:3001" } }
```

Start the bridge:
```
rustclaw channels login
```

The bridge runs locally and communicates over WebSocket.
