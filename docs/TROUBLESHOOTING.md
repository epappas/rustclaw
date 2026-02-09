# Troubleshooting

## Crates.io Network Errors

If `cargo test` fails with `Could not resolve host: index.crates.io`, check your network or proxy settings.

## WhatsApp Bridge Fails to Start

- Ensure Node.js >= 20 is installed
- Run `rustclaw channels login` again
- Check that `~/.rustclaw/bridge/dist/index.js` exists

## No Responses From Channels

- Verify tokens and `enabled` flags in config
- Check logs from `rustclaw gateway`

## Tool Access Denied

- If `tools.restrictToWorkspace` is true, tools can only access the workspace directory
