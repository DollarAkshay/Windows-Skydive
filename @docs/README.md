# Windows Skydive documentation

The [CLI](../src/main.rs) and [tray app](../desktop/src/main.rs) start the same [Rust MCP server](../src/lib.rs). The MCP client runs the model. Start with the [installation guide](../README.md) to connect a PC or the [Hermes skill](../SKILL.md) to choose a tool.

See [project state](project-state.md) for the current release and client compatibility.

## Public repository privacy

Windows Skydive is a public, open-source GitHub project. Document how the software works, how to reproduce a test and what it verifies. Keep personal activity such as file transfers, installations and work on individual PCs out of project documentation.

Use fictional examples in code, tests, documentation, screenshots, commit messages and release notes. Never publish personal identifiers, real PC names, hostnames, IP addresses assigned to users or devices, tailnet domains, user-specific paths, private configuration or credentials. Check generated files and images for these details before committing or publishing them.

## Find a guide

| I need to... | Read first | Then inspect |
| --- | --- | --- |
| Install, update or connect a PC | [Operator instructions](../README.md) | [Troubleshooting](development.md#troubleshooting) |
| Understand what works today | [Verification record](development.md#verification-record) | [Live check](development.md#live-check-on-an-authorized-test-pc) |
| Trace a call or a lost response | [Request flow](architecture.md#example-request) | [Protocol behavior](architecture.md#protocol-behavior) |
| Change a port, token or startup check | [Connection changes](change-map.md#connection-and-credentials) | [Rust bridge](../src/lib.rs) |
| Change AX, GUI, zoom or HCU | [Tool changes](change-map.md#tools-and-desktop-state) | [Mock peer](../src/tests.rs) |
| Edit the tray or frontend | [UI changes](change-map.md#tray-and-window) | [Rust commands](../desktop/src/main.rs) and [JS caller](../ui/app.js) |
| Debug a stop or restart | [Process lifetime](change-map.md#stop-and-restart) | [State invalidation](architecture.md#when-state-becomes-invalid) |
| Build or package a release | [Build checks](development.md#work-locally-without-connecting-a-desktop) | [Release changes](change-map.md#build-and-distribution) |
| Work on the browser extension | [Browser integration](browser.md) | [Chrome Web Store listing and permissions](web-store.md) |
| Prepare release notes | [Release notes template](development.md#release-notes) | [Published releases](https://github.com/DollarAkshay/Windows-Skydive/releases) |

## Runtime files

| Location | Contents |
| --- | --- |
| `%LOCALAPPDATA%\Windows-Skydive` | Tray settings, activity logs, extracted HCU runtime and the browser native host manifest |
| `%LOCALAPPDATA%\GUI-Owl-MCP` | Bearer token, generated Hermes configuration and browser pipe discovery file |
| `dist/` | Build outputs for the [portable app](development.md#build-the-portable-exe) and [extension](browser.md#build-and-distribute) |

Use the [verification record](development.md#verification-record) for test coverage and [GitHub releases](https://github.com/DollarAkshay/Windows-Skydive/releases) for version history.
