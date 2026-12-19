# Change map for Windows Skydive

[Start here](../AGENTS.md) · [Request flow](architecture.md) · [Test commands](development.md)

Pick the section for the behavior you want to change. Each section names the source, the other code that depends on it and the check that can catch a regression.

## Connection and credentials

**Entry points.** [src/lib.rs](../src/lib.rs) owns `PORT`, `config_dir`, `credentials`, `authorize`, `router` and `run`. Both executables use these functions.

| Input or change | What else depends on it | How to check |
| --- | --- | --- |
| Tailscale IP or port | The listener, exact HTTP Host, URL shown in the tray, generated YAML and the operator's tailnet policy | Compare the values produced from the same host. Update the mock Host in [src/tests.rs](../src/tests.rs) and [setup instructions](../README.md#prepare-the-target-pc) when changing the default. |
| HTTP path | The route in `router`, URL in `credentials`, URL passed to `ready` and mock request URI | Exercise the new path with the in-memory router. Verify the generated endpoint and displayed endpoint agree. |
| Token or settings location | Both executables reuse the same files. The README links the private YAML. Desktop preferences are separate. | Test with synthetic credentials in an isolated directory. Check first creation, reuse, rejection of malformed input and preservation of the old token during an upgrade. |
| Host, Origin or bearer policy | Any accepted request can reach the real desktop. Browser and native HTTP clients send different headers. | Run `rejects_invalid_credentials_hosts_and_origins_before_dispatch`. Add the new rejection case and assert nothing reached the mock desktop. |

The folder name `GUI-Owl-MCP` is a compatibility choice. Renaming it silently would create a new token on each PC and leave existing Hermes clients using the old one. Never inspect a real token to debug this. The [operator guide](../README.md) owns the rotation procedure.

## Tools and desktop state

**Input.** Hermes sends a tool name and arguments. The installed HCU process provides the schemas. Start with [handle, exchange and handshake](../src/lib.rs) and the simulated peer in [src/tests.rs](../src/tests.rs).

**Output.** Hermes receives the HCU result or error. AX references can be used by later calls in the same HCU process. GUI image blocks pass through without decoding. The bridge has no image history or reasoning budget.

- **Changing a tool name or adding a capability** affects both the call allowlist in `handle` and the discovery filter in `exchange`. The startup handshake also requires both current names. Test discovery, direct calls to unlisted names and what happens when a required tool is missing.
- **Updating HCU** requires a matched set of runtime files. Record the upstream version or commit used for the live check. Compare the actual `tools/list` schemas before changing example arguments. The bridge does not pin an HCU version in Cargo.
- **Changing coordinates** affects screenshots, zoom and input together. For example, if a future monitor crop starts at frame pixel (680, 0), a point at (20, 30) in an unscaled crop refers to (700, 30) in the full frame. A resized crop also requires scale conversion. Apply the offset and scale once. Never assume the monitor resolution equals the returned frame size.
- **Checking the result** starts with `preserves_ax_refs_and_png_on_one_stdio_connection`. It proves message forwarding. A real visual check must separately confirm where an input lands. For a coordinate change include a secondary monitor to the left of the primary and a window spanning the boundary.

## Tray and window

[desktop/src/main.rs](../desktop/src/main.rs) owns the server task and tray menu. [ui/index.html](../ui/index.html) supplies the controls, [ui/style.css](../ui/style.css) supplies the layout and [ui/app.js](../ui/app.js) calls the Tauri command `control`.

| Input | Current behavior | Change risk |
| --- | --- | --- |
| `control` | JS polls every 900 ms and reads phase, endpoint, uptime, settings and log revision. Start and Stop use phase. | Keep the JS phase names in sync with Rust. Check Start, cancellation, bind failure and Stop. |
| `save` | Rust validates the port and retention. The GUI passes the port to `serve_desktop`. | Check the endpoint, Host and YAML match. Keep CLI defaults unchanged. |
| `history`, `clear_logs`, `open_logs` | [activity.rs](../desktop/src/activity.rs) owns daily files. [summary.rs](../desktop/src/summary.rs) describes requests. | Check redaction, pagination, outcome handling and retention using synthetic data. |
| Window close or tray menu | Closing hides the window. The tray can reopen it, stop the server or quit the app. | Verify reopening preserves server state and Quit releases the port. |

[desktop/tauri.conf.json](../desktop/tauri.conf.json) sets the initial and minimum window sizes, embedded frontend directory and content security policy. Check long error messages and Windows display scaling when changing the layout. Keep documentation outside `ui/` because Tauri embeds that directory.

## Stop and restart

[The CLI](../src/main.rs) handles Ctrl+C. [The tray](../desktop/src/main.rs) sends a one-shot cancellation signal and waits for the server future to drop before reporting Stopped. [The bridge](../src/lib.rs) watches Escape and child exit while serving requests.

If a restart fails, first determine which process holds the port. Check whether the old process exited before trying to start another. A closed window can leave the tray app running. A timeout can follow a delivered input. Never use a blind retry to recover a lost response.

For a lifecycle change, simulate a closed pipe and a mismatched response ID. On an authorized desktop, test start, stop, restart and Escape separately. Confirm fresh discovery and a new GUI frame after restart.

## Build and distribution

[Cargo.toml](../Cargo.toml) defines the CLI package and workspace. [desktop/Cargo.toml](../desktop/Cargo.toml) names the tray package and depends on the root library by path. [desktop/build.rs](../desktop/build.rs) runs the Tauri build. [Cargo.lock](../Cargo.lock) records dependency resolution.

When changing versions, compare both manifests, the Tauri version and the MCP version emitted by the library. When renaming, also check Rust crate imports, client and server identity, window and tray labels, [the icon](../desktop/icons/icon.ico), package names and the [release handoff](development.md#release-handoff). A successful CLI build alone misses the embedded frontend.

## Keeping the map current

- Put operator steps in [README](../README.md), runtime behavior in [architecture](architecture.md), cross-file dependencies here and test evidence in [development](development.md).
- Add a route to [AGENTS.md](../AGENTS.md) only when a recurring task needs a different starting point. Link to an existing explanation rather than copying it.
- After changing docs, follow one route from the root as a new contributor. Verify that the cited function still exists, the links resolve and the stated check actually detects the failure described. Keep hypothetical features clearly marked.
