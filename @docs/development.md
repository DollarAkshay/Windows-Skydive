# Development and verification

[Agent guide](../AGENTS.md) · [Request flow](architecture.md) · [Installation](../README.md)

## Work locally without connecting a desktop

Use PowerShell at the repository root with the [Windows prerequisites](../README.md#build-on-windows-x64). The workspace defaults to the CLI package. Include `--workspace` to check the Tauri app too.

```powershell
cargo fmt --all --check
cargo test --locked --workspace
cargo build --locked --workspace --release
```

These commands do not start HCU or bind the MCP port. Cargo may fetch dependencies. The static frontend uses plain JavaScript. Rebuild after changing HTML, CSS or JS. The build produces `target\release\windows-skydive.exe` and `target\release\windows-skydive-gui.exe`.

[The tests](../src/tests.rs) use an in-memory HTTP router and a simulated stdio peer. They check access rejection, initialization, the two-tool restriction, response IDs, AX reference forwarding and image payload forwarding. The image fixture checks transport only. The tests do not exercise real windows, screen capture, WebView2, Tailscale or Hermes.

For a bridge change, add a failing request and expected response to the in-memory tests first. For a UI change, check the action strings in [app.js](../ui/app.js) against [control](../desktop/src/main.rs). A successful build alone does not verify the tray controls.

## Verification record

**Desktop redesign, v0.1.1 working tree.** Five bridge tests and four desktop tests passed offline. The latter cover settings bounds, AX and GUI summaries, field omission, daily history, retention and pagination. A Node mock exercised the frontend with simulated Tauri responses. Real WebView2 rendering, clipboard, tray, HCU and desktop input remain unverified.

**Baseline at commit `fbcfb26` (v0.1.0).** Both Windows x64 MSVC release executables built. Formatting and four in-memory Rust tests passed. No live Hermes connection, real HCU build, Windows input, tray behavior or multi-monitor mapping was verified by that run. The next useful live check is discovery followed by read-only AX observation on a designated PC.

Keep this section as the latest verified snapshot. When replacing it, identify the tested revision, the HCU build if used, the commands or interactions actually run and any remaining gaps. Never include real window titles, screenshots, tokens or device addresses.

## Focused checks

Run one test by name when investigating a change. The root library holds the tests.

```powershell
cargo test --locked --lib preserves_ax_refs_and_png_on_one_stdio_connection
```

| Test in [src/tests.rs](../src/tests.rs) | Evidence | Remaining gap |
| --- | --- | --- |
| `rejects_invalid_credentials_hosts_and_origins_before_dispatch` | Invalid headers fail before the mock channel receives work. | Live Tailscale binding and tailnet permissions. |
| `mcp_handshake_and_restricted_tools` | HTTP initialization, notification acknowledgement and refusal of a PowerShell call. | Real Hermes negotiation and client reconnects. |
| `preserves_ax_refs_and_png_on_one_stdio_connection` | The mock peer receives the AX reference, the extra tool is filtered and a synthetic image payload reaches the HTTP result. | Actual screenshot quality, UI Automation support and reference validity. |
| `rejects_mismatched_response_ids` | An unexpected child response ID fails the exchange. | Child termination and port reuse after failure. |

For a new protocol case, use `request` and `test_app` for HTTP behavior. Use the duplex stream when the child reply matters. Specify the expected message sequence, assert the returned value and check whether disallowed input reached the peer. [Protocol behavior](architecture.md#protocol-behavior) distinguishes an HTTP rejection from a JSON-RPC error.

## Live check on an authorized test PC

1. Confirm the target PC and use a disposable, unlocked desktop. Close sensitive windows. Follow the [installation steps](../README.md#prepare-the-target-pc). Start only one executable.
2. Confirm Settings shows the Tailscale URL. In Hermes, check that tool discovery returns AX and GUI. If the old GUI-Owl tools appear, check which executable owns port 8766 and reconnect the client.
3. Ask for AX with `{"mode":"apps"}`. Observe a disposable window using its returned reference. Do not reuse a reference from another run.
4. If screen capture is authorized, request GUI with `{"actions":[{"type":"screenshot"}]}`. Verify the image reaches the client and use a region inside that frame for zoom. Do not store the screenshot in the repo.
5. If input testing is authorized, use a blank unsaved editor. Type a short test string once and verify what appeared. Stop if the foreground window changes.
6. Press Escape and verify that the endpoint stops accepting requests. Restart and confirm fresh discovery. Verify that closing the window leaves the tray app running and Quit exits it.

## Troubleshooting

| Symptom | First check |
| --- | --- |
| Missing HCU file | Look beside the executable, including under `target\debug` for a debug build. |
| Port unavailable | Check for an old scheduled task or another running instance. |
| HTTP 401 | Check that Hermes uses this PC's bearer token. Never paste the value into an issue. |
| HTTP 403 | Compare Host with the exact Tailscale IP and port. Browser requests carrying Origin are rejected. |
| Busy or lost reply | Check the desktop before retrying. A previous request could have sent input. |
| Zoom fails after a layout change | Request a new screenshot before choosing coordinates. |

## Release handoff

### Build the portable EXE

Place the three matched HCU files listed in the [setup guide](../README.md#prepare-the-target-pc) in the ignored repository-root bin folder, or set `HCU_RUNTIME_DIR` to their absolute directory. Build with trusted inputs. The embedded hashes detect cache changes and do not authenticate the original files.

```powershell
cargo build --locked --release -p windows-skydive-gui --features portable
New-Item -ItemType Directory -Force dist
Copy-Item target\release\windows-skydive-gui.exe dist\Windows-Skydive.exe
```

Copy the output immediately. An ordinary desktop build writes the same target filename without the payload. Ship only the portable copy. For an extraction-only test, start it with `--prepare-runtime` and a disposable child-process LOCALAPPDATA. Expect exit code zero and compare the three extracted files with the inputs using Get-FileHash. Repeat to verify unchanged timestamps, then damage a disposable copy and verify recovery. This test exits before the tray or server starts.

The initial portable release passed those checks and the four workspace tests. Desktop input and real Hermes connectivity still require an authorized live check.

### Standard build

Package the two release executables and README together. Keep HCU binaries and local state outside the archive. Record the commit, tested HCU version, checks performed and any untested behavior in the handoff. The initial bridge tests use mocks. Treat real PC compatibility as unverified until a live check is recorded.
