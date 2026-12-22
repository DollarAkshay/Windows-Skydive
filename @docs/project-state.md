# Windows Skydive project state

[Documentation map](README.md) · [Release history](https://github.com/DollarAkshay/Windows-Skydive/releases)

## Windows app and CLI

[Version 0.2.3](https://github.com/DollarAkshay/Windows-Skydive/releases/tag/v0.2.3) uses the same Rust MCP server in the CLI and tray app. The default listener is `127.0.0.1:8766`. On Tailscale, the server accepts its IPv4 address and discovered MagicDNS names on the configured port. The displayed URL and generated Hermes configuration prefer the short name.

## Client compatibility

| Component | Behavior |
| --- | --- |
| Desktop tools | AX uses Microsoft HCU. The native Windows tools provide system information, screenshots, mouse and keyboard input. |
| Screenshots | Version 0.2.2 and later return JPEG at quality 85. Version 0.2.1 returns PNG. |
| Mouse and keyboard | Version 0.2.2 and later use `observe` and return an acknowledgement by default. Version 0.2.1 uses `return_screenshot` and captures by default. |
| Browser | The optional Chromium extension enables read-only `dom` queries on the focused tab. Desktop 0.2.3 and extension 0.2.2 support hostnames and result counts in activity logs. Older extensions can report totals without a hostname. |

Check `tools/list` for the connected server's schemas. The [tool guide](../README.md#mcp-tools) describes the arguments and the [browser guide](browser.md) covers extension setup.

## Verification

The [verification record](development.md#verification-record) documents offline test coverage. The [live checks](development.md#live-check-on-an-authorized-test-pc) cover client discovery and desktop input. Extension connectivity requires a separate [focused-tab check](browser.md#test-the-unpacked-extension).
