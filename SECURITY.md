# Security Policy

## Reporting a Vulnerability

If you discover a security issue, please report it privately.

- Email: security@rustclaw.local
- Include: affected version, reproduction steps, and impact

We will acknowledge receipt within 72 hours and provide a remediation plan as soon as possible.

## Supported Versions

We currently support the latest main branch and the most recent tagged release.

## Security Guidance

- Do not commit API keys or secrets to the repository.
- Store secrets in `~/.rustclaw/config.json` or environment variables.
- Limit tool access to the workspace with `tools.restrictToWorkspace` when running in shared environments.
- Keep the WhatsApp bridge running only on trusted machines.
