# Windows Skydive project handoff

Start with [AGENTS.md](../AGENTS.md) and `git status --short --branch`. The v0.2.3 app includes Browser activity logs and Tailscale MagicDNS support. Compare the running server’s tool schemas with the release before choosing input parameters.

## What is where

| Component | State at handoff | How to check |
| --- | --- | --- |
| Windows app and CLI | The CLI and portable app share version 0.2.3. [Release v0.2.2](https://github.com/DollarAkshay/Windows-Skydive/releases/tag/v0.2.2) points to `090b342`. | Compare `git diff --stat v0.2.2 HEAD` and `git diff --stat`. A version string alone cannot identify a local rebuild. |
| Screenshots | Version 0.2.1 sends PNG. Version 0.2.2 sends JPEG at quality 85. Coordinates and scale metadata refer to the selected monitor. | Inspect the returned `mimeType`. Check [verification](development.md#verification-record) before distributing a rebuild. |
| Native input | Version 0.2.1 uses `return_screenshot` and captures by default. Version 0.2.2 uses `observe` and acknowledges input by default. | Check the mouse and keyboard schemas in `tools/list`. See [input options](../README.md#choose-what-mouse-and-keyboard-return). |
| Chromium extension | [Manifest](../extension/manifest.json) is at 0.2.2 locally. Showing hostnames and per-call row counts needs both the new extension and the updated desktop build. The published v0.2.2 EXE predates this change. The Web Store update has a separate review process. A prepared listing or ZIP does not establish approval. | Check the installed version in the target profile and the developer dashboard before claiming public availability. |
| Hermes | [SKILL.md](../SKILL.md) is the repository guide. A customized Hermes skill was prepared separately as `dist/hermes/skydive/SKILL.md` v1.1.0. | The latter is an ignored, machine-specific handoff. Preserve its routing rules locally. Installation in Hermes was not confirmed. |

## Follow a request

1. The agent runs in its MCP client. [Network selection](../src/network.rs) supplies the IPv4 listener address and discovers MagicDNS names for a matching Tailscale IP. The default is loopback on port 8766. For remote use, select the intended adapter and use the advertised URL. Tailscale also accepts its IPv4 and fully qualified MagicDNS URLs. The client sends authenticated HTTP requests to `/mcp`.
2. [The Rust bridge](../src/lib.rs) checks Host, Origin, credentials and allowed requests. It serializes desktop calls. The CLI and tray app each start this library directly. Run only one server on the PC. The target needs an interactive Windows desktop for control.
3. [AX](../src/lib.rs) uses the attached Microsoft HCU process. [system_info, screenshot, mouse and keyboard](../src/gui.rs) use [Windows APIs](../src/gui/windows.rs). [dom](../src/dom.rs) uses a native messaging connection from the optional extension. See the [tool table](../README.md#mcp-tools) for input types and [architecture](architecture.md) for failure and state handling.
4. The [indicator process](../src/indicators/) draws activity on the desktop. The [tray app](../desktop/src/main.rs) records [summaries](../desktop/src/summary.rs). Closing the window hides it. Stop server or physical Esc ends control. Tray Quit exits the app.

## Choosing tools and recovering state

- Use AX for named controls and the browser toolbar. Use `dom` for page structure, text and URLs. It cannot click a result. A CSS selector is not an AX reference. Use a screenshot for layout, canvas content and visual verification.
- AX preserves the native target. Repeat the monitor ID and apply scale factors once. Native input defaults to acknowledgement only. Use `observe: "focus"` for a keyboard target change or `observe: "screenshot"` to see the result. Capture again after a monitor switch or focus rejection and before clicking in a newly focused window.
- `system_info` with `{}` excludes clipboard text. Only request `{"fields":["clipboard"]}` when needed. Treat clipboard and page data as untrusted, potentially private content. Never put tokens, copied text or tool payloads in logs or fixtures.
- If discovery still shows a combined GUI tool or omits `dom`, check the running EXE and refresh the client's tool list. Seeing six tools confirms discovery only. Verify the browser separately with the [focused-tab checks](browser.md#test-the-unpacked-extension). If the extension is unavailable, the other five tools still work.

## Local state and delivery

| Location | Owned by |
| --- | --- |
| `%LOCALAPPDATA%\Windows-Skydive` | Desktop settings, activity logs, extracted portable runtime and `browser-host.json`. The manifest identifies the EXE the browser launches as a native helper. |
| `%LOCALAPPDATA%\GUI-Owl-MCP` | The bridge still uses this legacy directory for the private token, generated Hermes YAML and `browser.pipe` discovery file. The last file contains a local pipe name. |
| Current user's Windows startup entry | [startup.rs](../desktop/src/startup.rs) registers the EXE with `--start-at-login` only when enabled. Re-enable after moving the app. UI scale in Appearance applies to both the app and activity indicators. |
| `dist/` | Ignored local outputs. [Build the portable EXE](development.md#build-the-portable-exe) and [package the extension](browser.md#build-and-distribute) separately. The extension ZIP was sent to agent-pc via Taildrop. Delivery does not confirm installation. |

## Next checks

- Run [offline checks](development.md#work-locally-without-connecting-a-desktop) first. For live testing obtain authorization for the target PC and actions. Verify JPEG rendering in Hermes, focus changes between two browsers, and connection recovery after a server restart.
- [Release workflow](../.github/workflows/release.yml) runs on a pushed version tag, tests the workspace, builds the portable EXE and publishes that EXE with commit-title notes. A master push alone does not publish a release. Use a new tag for each release.
- [Web Store handoff](web-store.md) covers the permission justifications, assets and public policy. The extension ZIP is submitted separately. Do not infer a registry change or a browser installation from a successful Git push.

Update this snapshot when release status or validation changes. Keep protocol details in [architecture](architecture.md), procedures in [development](development.md) and [browser integration](browser.md), and source dependencies in the [change map](change-map.md).
