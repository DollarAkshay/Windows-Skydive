# Change map for Windows Skydive

[Documentation map](README.md) · [Request flow](architecture.md) · [Test commands](development.md)

Pick the section for the behavior you want to change. Each section names the source, the other code that depends on it and the check that can catch a regression.

## Connection and credentials

**Entry points.** [src/lib.rs](../src/lib.rs) owns `PORT`, `config_dir`, `credentials`, `authorize`, `router` and `run`. Both executables use these functions.

| Input or change | What else depends on it | How to check |
| --- | --- | --- |
| Network or port | [network.rs](../src/network.rs) resolves the listener IPv4 address and discovers MagicDNS names. `serve_desktop` builds the accepted HTTP Hosts, tray URL and generated YAML. | Compare the endpoint and YAML with the accepted hosts. Run the MagicDNS and wildcard tests in [src/tests.rs](../src/tests.rs). Update the [setup instructions](../README.md#prepare-the-target-pc) when changing the default. |
| HTTP path | The route in `router`, URL in `credentials`, URL passed to `ready` and mock request URI | Exercise the new path with the in-memory router. Verify the generated endpoint and displayed endpoint agree. |
| Token or settings location | Both executables reuse the same files. The README links the private YAML. Desktop preferences are separate. | Test with synthetic credentials in an isolated directory. Check first creation, reuse, rejection of malformed input and preservation of the old token during an upgrade. |
| Host, Origin or bearer policy | Any accepted request can reach the real desktop. Browser and native HTTP clients send different headers. | Run `rejects_invalid_credentials_hosts_and_origins_before_dispatch`. Add the new rejection case and assert nothing reached the mock desktop. |

The folder name `GUI-Owl-MCP` is a compatibility choice. Renaming it silently would create a new token on each PC and leave existing Hermes clients using the old one. Never inspect a real token to debug this. The [operator guide](../README.md) owns the rotation procedure.

## Tools and desktop state

For a browser change, trace [worker.js](../extension/worker.js), [read.js](../extension/read.js), [popup.js](../extension/popup.js), [native host](../desktop/src/chrome.rs) and [server routing](../src/dom.rs). A permission or data flow change also needs a [privacy policy](../extension/PRIVACY.md) and [store disclosure](web-store.md) review. Run the [browser checks](browser.md#build-and-distribute).

**Input.** HCU provides AX. [Native GUI](../src/gui.rs) owns four native schemas and [Windows calls](../src/gui/windows.rs).

**Output.** AX returns text. system_info returns requested metadata. Keep clipboard opt-in in [fields](../src/gui.rs) and log only the action in [summary.rs](../desktop/src/summary.rs). Test with synthetic UTF-16. Mouse and keyboard accept `observe`. The default `none` preserves the target. Use `focus` to update keyboard focus or `screenshot` for focus and a JPEG at quality 85 with scale factors. Keep both tool schemas, [agent guidance](../SKILL.md) and the [tool table](../README.md#mcp-tools) in sync. AX preserves the last native observation.

Keep the HTTP allowlist, native GUI and [dom schema](../src/dom.rs) in sync. Only AX needs HCU. Check [the extension reader](../extension/read.js) against [the synthetic page](../tests/dom.html). The Web Store link and automatic per-user host registration live in [chrome.rs](../desktop/src/chrome.rs). Keep the popup and [worker](../extension/worker.js) in sync with native host status messages. Follow [browser release steps](browser.md) when changing the Web Store build.
- **Updating HCU** requires a matched set of runtime files. Record the upstream version or commit used for the live check. Compare the actual `tools/list` schemas before changing example arguments. The bridge does not pin an HCU version in Cargo.
Native GUI points are monitor-local pixels. Add the signed Windows origin exactly once.
Test negative origins, bounds, JPEG dimensions and color channels and discovery in Rust. Live monitor checks need permission.

## Tray and window

[desktop/src/main.rs](../desktop/src/main.rs) owns the server task and tray menu. [ui/index.html](../ui/index.html) supplies the controls, [ui/style.css](../ui/style.css) supplies the layout and [ui/app.js](../ui/app.js) calls the Tauri command `control`.

| Input | Current behavior | Change risk |
| --- | --- | --- |
| `start_at_login` | [startup.rs](../desktop/src/startup.rs) reads or changes the current user's Run entry. | Check quoted paths, toggling, and that manual launches stay stopped. |
| `control` | JS polls every 900 ms and reads phase, endpoint, uptime, settings and log revision. Start and Stop use phase. | Keep the JS phase names in sync with Rust. Check Start, cancellation, bind failure and Stop. |
| `save` | Dropdowns save on selection. Text and number fields save on change when focus leaves the field or Enter is pressed. The UI shows a toast after Rust saves the settings. Rust validates the port and retention. The GUI passes the network and port to `serve_desktop`. | Check the endpoint, Host and YAML match. Check localhost defaults, older Tailscale settings and custom addresses in the single-select dropdown. |
| `history`, `clear_logs`, `open_logs` | [activity.rs](../desktop/src/activity.rs) owns daily files. [summary.rs](../desktop/src/summary.rs) describes requests. | Keep category names in sync with the JS filters and CSS badges. Pass browser read details separately from MCP results. Check older extensions without hostname and count fields. Check redaction, search, pagination, outcome handling and retention using synthetic data. |
| Window close or tray menu | Closing hides the window. The tray can reopen it, stop the server or quit the app. | Verify reopening preserves server state and Quit releases the port. |

[desktop/tauri.conf.json](../desktop/tauri.conf.json) sets the initial and minimum window sizes, embedded frontend directory and content security policy. Check long error messages and Windows display scaling when changing the layout. Keep documentation outside `ui/` because Tauri embeds that directory.

## Stop and restart

[The CLI](../src/main.rs) handles Ctrl+C. [The tray](../desktop/src/main.rs) sends a one-shot cancellation signal and waits for the server future to drop before reporting Stopped. [The bridge](../src/lib.rs) watches Escape and child exit while serving requests.

If a restart fails, first determine which process holds the port. Check whether the old process exited before trying to start another. A closed window can leave the tray app running. A timeout can follow a delivered input. Never use a blind retry to recover a lost response.

For a lifecycle change, simulate a closed pipe and a mismatched response ID. On an authorized desktop, test start, stop, restart and Escape separately. Confirm fresh discovery and a new GUI frame after restart.

## Build and distribution

[Cargo.toml](../Cargo.toml) defines the CLI package and workspace. [desktop/Cargo.toml](../desktop/Cargo.toml) names the tray package and depends on the root library by path. [desktop/build.rs](../desktop/build.rs) runs the Tauri build. [Cargo.lock](../Cargo.lock) records dependency resolution. Local releases and the tag workflow use [build-release.ps1](../build-release.ps1) to replace the portable EXE and its checksum in `dist/`.

When changing versions, compare both manifests, the Tauri version, the app version in [SKILL.md](../SKILL.md) and the MCP version emitted by the library. When renaming, also check Rust crate imports, client and server identity, window and tray labels, [the icon](../desktop/icons/icon.ico), package names and the [release handoff](development.md#release-handoff). A successful CLI build alone misses the embedded frontend.

## Keeping the map current

- Put operator steps in [README](../README.md), runtime behavior in [architecture](architecture.md), cross-file dependencies here and test evidence in [development](development.md).
- Add a route to the [documentation map](README.md) only when a recurring task needs a different starting point. Link to an existing explanation rather than copying it.
- After changing docs, follow one route from the root as a new contributor. Verify that the cited function still exists, the links resolve and the stated check actually detects the failure described. Keep hypothetical features clearly marked.

## Cursor and activity indicators

Check the start and finish events in src/lib.rs, privacy rules in src/indicators.rs and drawing in src/indicators/render.rs. Keep the helper entry point ahead of Tauri initialization and runtime extraction. ToastSettings in src/indicators.rs stores toast_corner, toast_size and toast_ms. The desktop flattens these into settings.json. The existing toast_size key controls UI scale for the app, toasts, glow and ripples. Check the compact navigation in ui/style.css at 200% in a 620 × 500 window. Check preview_toast, bearer_token and their handlers in ui/app.js when editing Settings. Verify old settings still default to bottom left.
