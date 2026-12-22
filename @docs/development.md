# Development and verification

[Documentation map](README.md) · [Request flow](architecture.md) · [Installation](../README.md)

## Work locally without connecting a desktop

Use PowerShell at the repository root with the [Windows prerequisites](../README.md#build-on-windows-x64). The workspace defaults to the CLI package. Include `--workspace` to check the Tauri app too.

```powershell
cargo fmt --all --check
cargo test --locked --workspace
cargo build --locked --workspace --release
```

These commands do not start HCU or bind the MCP port. Cargo may fetch dependencies. The static frontend uses plain JavaScript. Rebuild after changing HTML, CSS or JS. The build produces `target\release\windows-skydive.exe` and `target\release\windows-skydive-gui.exe`.

[The tests](../src/tests.rs) use an in-memory HTTP router and a simulated stdio peer. They check access rejection, initialization, six-tool discovery, response IDs and AX reference forwarding. The native GUI tests encode and decode synthetic pixels. The tests do not exercise real windows, screen capture, WebView2, Tailscale or Hermes.

For a bridge change, add a failing request and expected response to the in-memory tests first. For a UI change, check the action strings in [app.js](../ui/app.js) against [control](../desktop/src/main.rs). A successful build alone does not verify the tray controls.

## Verification record

**MagicDNS host discovery, v0.2.3.** All 37 offline workspace Rust tests passed. Synthetic Tailscale status JSON covers the local IPv4 match, device renames, trailing dots and unavailable names. In-memory HTTP requests cover the IP, short name, full name, arbitrary names, incorrect ports, bearer authentication and Origin rejection. Live Tailscale DNS and Hermes connections remain unverified.

**Browser read details, `fca62ff`.** All 35 offline Rust tests, five mock worker tests and both synthetic native host protocols passed. Headless Edge passed the DOM fixture and displayed a hostname and counts under the Browser filter using mock history. The extension 0.2.2 ZIP matched all ten packaged source files. Live desktop, extension and Hermes checks remain pending.

**Browser activity, `5ea5cf7`.** All 33 offline Rust tests passed, including synthetic checks for browser summaries, privacy, category search and older rows. A headless Edge check with mock history verified the teal badge and the Browser and All filters. Live WebView2 and browser activity remain unverified.

**v0.2.2 release preparation.** All 33 offline Rust tests, five mock browser worker tests and both synthetic native host protocols passed. The portable EXE reported 0.2.2 and matched its SHA-256 file. An isolated extraction matched all four entries in `bin/hcu.zip`, reused unchanged files and repaired a modified copy. No live desktop, browser or Hermes session was used.

**Native input and JPEG screenshots, based on `894edd3`.** Formatting, all 33 offline workspace tests and both release builds passed. Mock discovery checks the three observation modes and the default. Synthetic frames check keyboard and mouse eligibility after focus and monitor changes. The `bounded_jpeg` test decodes a synthetic red 1920 × 1080 image and checks its MIME type, dimensions and color channels. Live focus timing, input delivery, desktop capture and Hermes integration remain unverified.

**v0.2.1 release preparation.** The portable build reported 0.2.1. The SHA-256 check and isolated extraction, reuse and recovery checks passed against the four bundled files. Both native relay protocols passed with simulated endpoints. The local versioned ZIP matched the extension source at packaging time. No live Chrome to Hermes round trip or public store approval was established by these checks.

**Extension 0.2.1 local build.** The mock pipe test switches between two connected clients and checks rejection when neither has focus. The worker test verifies that blur keeps the connection open.

**Extension 0.2 local build.** Five mocked worker tests cover the handshake, following focus, restricted pages, setup errors and the latest summary. The portable EXE passed [synthetic native host tests](../tests/browser-host.ps1) for the published 0.1 protocol and 0.2 offline-to-connected transition. The popup was rendered with mock data and the DOM fixture passed in isolated Edge. Live Chrome, Brave, real site permissions and Hermes still need operator testing.

**Windows sign-in.** The offline Rust test checks quoting and Unicode paths. A mocked Settings check covered enabling, reloading, recovering from a denied change and disabling. Registry writes, real Windows sign-in, delayed adapter availability and live desktop control remain untested.

**Previous Chromium setup and clipboard.** 30 offline Rust tests and three mocked browser worker tests passed. Mocked Settings calls covered success and cancellation. Clipboard tests used synthetic UTF-16 and verified default exclusion. The portable build contains the dashboard ID and the single-button frontend. Its native host relayed two synthetic messages through a temporary pipe. Windows registry installation, live clipboard access, browser approval and a real browser-to-Hermes session remain unverified.

**Browser integration.** The offline workspace tests cover six-tool discovery, DOM argument checks, mock browser replies, Windows named pipe reconnection and the store URL. Run `node --test tests/browser-worker.cjs` for mock Chrome events. The [synthetic fixture](../tests/dom.html) passed in isolated headless Edge with simulated focus. A test build of the desktop helper relayed two synthetic frames in both directions with a temporary pipe. No registry writes, store installation, live Chrome sharing, HCU input or Hermes connection were tested. See [browser packaging](browser.md).

**Five-tool build.** Ten bridge and four desktop Rust unit tests passed. No live desktop or Hermes checks performed.

**Desktop redesign, v0.1.1 working tree.** Five bridge tests and four desktop tests passed offline. The latter cover settings bounds, AX and GUI summaries, field omission, daily history, retention and pagination. A Node mock exercised the frontend with simulated Tauri responses. Real WebView2 rendering, clipboard, tray, HCU and desktop input remain unverified.

**Baseline at commit `fbcfb26` (v0.1.0).** Both Windows x64 MSVC release executables built. Formatting and four in-memory Rust tests passed. No live Hermes connection, real HCU build, Windows input, tray behavior or multi-monitor mapping was verified by that run. The next useful live check is discovery followed by read-only AX observation on a designated PC.

Keep this section as the latest verified snapshot. When replacing it, identify the tested revision, the HCU build if used, the commands or interactions actually run and any remaining gaps. Never include real window titles, screenshots, tokens or device addresses.

## Focused checks

Run one test by name when investigating a change. The root library holds the tests.

```powershell
cargo test --locked --lib bounded_jpeg
```

| Test in [src/tests.rs](../src/tests.rs) | Evidence | Remaining gap |
| --- | --- | --- |
| `wildcard_checks_the_connection_destination` | A simulated TCP destination requires a matching Host. | Live wildcard listener. |
| `resolves_saved_adapter_after_dhcp_change` | Synthetic adapters cover IP changes, unavailable IDs and legacy Tailscale selection. | Windows adapter discovery and live DHCP changes. |
| `discovers_magic_dns_names_for_own_ipv4` in [network.rs](../src/network.rs) and `magic_dns_hosts_require_the_discovered_name_port_and_credentials` | Synthetic Tailscale status and in-memory HTTP requests cover valid names, IP compatibility and rejection of other hosts. | Live Tailscale DNS and Hermes connection. |
| `local_network_requires_the_exact_loopback_host` | Local mode selects loopback and the in-memory router rejects a Tailscale Host. | Live local HTTP and client connection. |
| `rejects_invalid_credentials_hosts_and_origins_before_dispatch` | Invalid headers fail before the mock channel receives work. | Live Tailscale binding and tailnet permissions. |
| `mcp_handshake_and_restricted_tools` | HTTP initialization, notification acknowledgement and refusal of a PowerShell call. | Real Hermes negotiation and client reconnects. |
| Native GUI tests | Synthetic JPEG, monitor bounds, request parsing and AX discovery | Live capture, focus changes and input delivery |
| `rejects_mismatched_response_ids` | An unexpected child response ID fails the exchange. | Child termination and port reuse after failure. |

For a new protocol case, use `request` and `test_app` for HTTP behavior. Use the duplex stream when the child reply matters. Specify the expected message sequence, assert the returned value and check whether disallowed input reached the peer. [Protocol behavior](architecture.md#protocol-behavior) distinguishes an HTTP rejection from a JSON-RPC error.

## Live check on an authorized test PC

1. Confirm the target PC and use a disposable, unlocked desktop. Close sensitive windows. Follow the [installation steps](../README.md#prepare-the-target-pc). Start only one executable.
2. Confirm Settings shows the selected adapter or loopback URL. In Hermes, check that tool discovery returns AX, system_info, screenshot, mouse, keyboard and dom. If the old GUI-Owl tools appear, check which executable owns port 8766 and reconnect the client.
3. Ask for AX with `{"mode":"apps"}`. Observe a disposable window using its returned reference. Do not reuse a reference from another run.
4. With authorization, list monitors and request each individually. Verify image dimensions and selected monitor before trying a disposable target.
5. If input testing is authorized, focus a blank disposable editor and take a screenshot. Call AX with `{"mode":"apps"}`, then type a short test string once with no `observe` parameter. Expect an acknowledgement without an image. Send `HOME` with `observe: "focus"` and check the reported window. Send `END` with `observe: "screenshot"` and verify the JPEG shows the typed text. Stop if the foreground window changes unexpectedly.
6. Press Escape and verify that the endpoint stops accepting requests. Restart and confirm fresh discovery. Verify that closing the window leaves the tray app running and Quit exits it.

## Troubleshooting

| Symptom | First check |
| --- | --- |
| Missing HCU file | Look beside the executable, including under `target\debug` for a debug build. |
| Port unavailable | Check for an old scheduled task or another running instance. |
| HTTP 401 | Check that Hermes uses this PC's bearer token. Never paste the value into an issue. |
| HTTP 403 | Compare Host with the exact listening IP and port. Browser requests carrying Origin are rejected. |
| Busy or lost reply | Check the desktop before retrying. A previous request could have sent input. |
| Wrong display or stale target | List monitors and take a new screenshot. |

## Release handoff

1. Finish the code, README and workflow changes. Update the version in both Cargo manifests, Cargo.lock, desktop/tauri.conf.json and the app version in [SKILL.md](../SKILL.md).
2. Run the workspace tests, build the portable EXE and verify the packaged runtime.
3. Commit the release changes. Check that the working tree is clean and the final commit includes all release files.
4. Create an annotated local tag with `git tag -a vX.Y.Z -m "Windows Skydive vX.Y.Z" HEAD`, substituting the release version. Verify the tag points to HEAD and report the tag and commit. The word “release” in a commit message alone does not trigger tagging.

Pushing the version tag triggers GitHub Actions to test, build and publish the EXE with a changelog generated from commit titles.

### Release notes

GitHub Actions publishes commit titles automatically. When preparing the final GitHub release description, review the changes since the previous tag and include only meaningful changes users will notice. Group related commits into one bullet. Leave out internal refactors, version bumps and commit hashes.

Use **Major Changes** for new capabilities or changes to how users work. Use **Minor Changes** for smaller improvements and fixes. Omit empty sections. Start major bullets with a bold feature name followed by a colon. Avoid em dashes. Use fictional device names and addresses in examples.

Replace the example bullets and version placeholders below. Keep the full changelog link at the bottom.

```markdown
## Major Changes

- **Browser Activity Logs:** Filter browser reads by selecting Browser in the activity log.

## Minor Changes

- Search for `dom` to find older browser reads.

[Full Changelog](https://github.com/DollarAkshay/Windows-Skydive/compare/vPREVIOUS...vCURRENT)
```

### Build the portable EXE

The [release workflow](../.github/workflows/release.yml) passes the pushed tag as `-ReleaseTag`. The script rejects a tag that differs from `v` followed by the version in `desktop/tauri.conf.json`. Local builds can omit the tag.

The portable build reads the four entries at the root of the tracked `bin/hcu.zip` with Windows tar.exe. Keep the same four filenames when replacing the archive. No loose files are needed. To build from an unpacked copy instead, set `HCU_RUNTIME_DIR` to the directory containing the same four entries.

```powershell
.\build-release.ps1
```

The script replaces `dist/Windows-Skydive.exe` and refreshes `dist/SHA256SUMS.txt` after a successful build. An ordinary desktop build writes the same target filename without the payload. Distribute only the portable EXE. For an extraction-only test, start it with `--prepare-runtime` and a disposable child-process LOCALAPPDATA. Expect exit code zero and compare the four extracted files with the inputs using Get-FileHash. Repeat to verify unchanged timestamps, then damage a disposable copy and verify recovery. This test exits before the tray or server starts.

The initial portable release passed those checks and the four workspace tests. Desktop input and real Hermes connectivity still require an authorized live check.

### Standard build

Distribute the portable `dist/Windows-Skydive.exe` only. Keep loose HCU binaries and local state out of releases. Record the commit, tested HCU version, checks performed and any untested behavior in the handoff. The initial bridge tests use mocks. Treat real PC compatibility as unverified until a live check is recorded.

## Indicator checks

Rust unit tests exercise pointer pixels, corner placement, default settings, label privacy and the inactivity timer. They never install the pointer. On an authorized test desktop, check cursor restoration on Stop, Escape, tray Quit and parent exit. Verify overlays stay out of native and resized screenshots on two displays with different scaling. Check click-through, corner selection, ripple alignment and no activity for system_info. Live verification is pending.
