<p align="center">
  <img src="@docs/images/orb.svg" width="88" alt="">
</p>
<h1 align="center">Windows Skydive</h1>
<p align="center"><strong>Give your AI agent a Windows desktop you can watch and stop.</strong></p>
<p align="center">
  <img src="@docs/images/badges.svg" width="474" alt="Windows x64 · MCP over HTTP · Tailscale · Rust and Tauri">
</p>
<p align="center">
  <a href="https://github.com/DollarAkshay/Windows-Skydive/actions"><img src="https://github.com/DollarAkshay/Windows-Skydive/workflows/Release%20Windows%20Skydive/badge.svg" alt="Release build status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-287754" alt="MIT license"></a>
</p>
<p align="center">
  <a href="https://github.com/DollarAkshay/Windows-Skydive/releases/latest/download/Windows-Skydive.exe"><img src="https://img.shields.io/badge/Download-latest_release-823acb?style=for-the-badge" alt="Download the latest portable Windows-Skydive.exe for Windows x64"></a>
</p>
<p align="center">
  <a href="https://github.com/DollarAkshay/Windows-Skydive/releases/latest">Release notes</a> ·
  <a href="#desktop-indicators">See it in action</a> ·
  <a href="#activity-logs">Activity logs</a> ·
  <a href="#prepare-the-target-pc">Setup</a> ·
  <a href="SKILL.md">Agent skill</a> ·
  <a href="#build-on-windows-x64">Build</a>
</p>

Run Skydive on the PC you want to control. Connect an agent like Hermes on the same PC, over a LAN or through a VPN, then ask it to open a folder, fill out a form or draw in Paint. You can follow along on the desktop and press **Esc** to stop the server.

## Desktop indicators

<p align="center">
  <img src="@docs/images/activity.gif" width="69%" alt="A purple pointer clicks the Projects folder. A ripple expands from its tip, the monitor border glows and a Left click toast appears.">
  <img src="@docs/images/toasts.png" width="27.8%" alt="Five example notifications with distinct icons for a mouse click, Ctrl + L, typing, a screenshot and finding an accessible control.">
</p>

*The illustration exaggerates the glow for visibility. The gallery shows five examples. Up to four notifications appear at once.*

- **Purple pointer.** The standard arrow turns purple while the server is running, even when idle. Text, link and resize cursors keep their usual shapes.
- **Monitor glow.** A rotating gradient outlines the display the agent is using. It fades after five seconds of inactivity. A status check or system information request leaves the border off.
- **Click ripple.** A ring expands from the pointer tip when Skydive sends a click. Rejected clicks leave no ripple.
- **Action notifications.** Mouse, shortcut, typing, screenshot and accessibility actions have distinct icons. Typing shows “Typing…” without displaying the text. The newest card sits closest to the selected corner.

In **Settings → Activity UI Settings**, scale the cards, glow and ripples together from 100% to 200%. Choose a corner and a duration of 1–3 seconds, then preview a single toast or a burst. Defaults are 125%, bottom left and two seconds.

## What can an agent do?

| Ask your agent | How Skydive helps |
| --- | --- |
| “Find the Save button in this window.” | Windows accessibility lets the agent find a named control and act on it without estimating coordinates. |
| “Draw a blue rectangle in Paint.” | The agent can inspect a screenshot, select a tool and drag across the canvas. |
| “Check the chart on my second monitor.” | The agent can capture a single display at native resolution or request a smaller image. |
| “Open the browser on my other PC.” | Give each PC a named MCP connection. The agent uses the desktop and apps on the selected machine. |

The agent runs on your client. The Windows PC needs **no local model or GPU inference runtime**. The portable app lives in the system tray and bundles its accessibility runtime.

<details>
<summary><strong>See the desktop app</strong> · Server status, uptime and recent activity</summary>

<p align="center"><img src="@docs/images/overview.png" width="720" alt="Skydive Home showing the server status, stop button, session uptime and five recent actions with sample data."></p>

Closing the window leaves the server running. Use **Stop server** or **Esc** to stop control, or **Quit** in the tray to exit the app.

</details>

## Activity logs

Search by action, filter by date or category, and hover over a row to see how long it took. The log records the result of each request. A successful click means Windows received the input. Check the app itself to confirm what changed.

<p align="center"><img src="@docs/images/logs.png" width="720" alt="Today's sample activity with search, category filters and five timestamped calls showing their results."></p>

Home shows the last five requests. Logs shows 100 per page. An automatic screenshot shares the input's row. A separate screenshot request gets its own row. A failed batch may have completed some actions.


<details>
<summary>Local storage and privacy</summary>

The desktop app stores `settings.json` and daily `logs\YYYY-MM-DD.jsonl` files under `%LOCALAPPDATA%\Windows-Skydive`. Logs are plaintext. They may include app names, control labels, window names, references, coordinates and shortcuts. They omit typed text fields, images, clipboard contents and raw tool payloads. The CLI does not write activity logs.

Retention defaults to 30 days. Older files are removed on launch, when retention changes and on the first write of a new local day. **Clear logs** permanently removes dated files after confirmation. New activity is logged immediately.

</details>

## Prepare the target PC

You'll need **Windows x64** and **WebView2**. Have a portable build ready or [build one from source](#build-on-windows-x64).

> [!WARNING]
> Anyone who can reach the endpoint and has the bearer token can read and control the signed-in desktop. Skydive uses plain HTTP. On a LAN, anyone who can intercept traffic could read the token and desktop data. Use an encrypted VPN or a trusted network and restrict the listening port to your client. Avoid exposing it directly to the internet. Screenshots and accessibility data may reach the client's model provider.

1. **Start Skydive.** Stop any previous computer-use server or scheduled task. Open the portable EXE and keep the desktop unlocked. Choose a connection before clicking **Start server**.

   - **Same PC** — In **Settings → Network → Listen on**, select **This PC only (127.0.0.1)**. The default URL is `http://127.0.0.1:8766/mcp`. Use the numeric address exactly. The separate CLI supports `windows-skydive.exe --local`.
   - **Remote PC** — Select the connected Wi-Fi, Ethernet or VPN adapter in **Settings → Network → Listen on**. Reopen Settings to refresh the list. Skydive uses the first preferred IPv4 address on that adapter. If the address changes, restart the server and copy the new endpoint.

   Settings save automatically. Press Enter or leave a text or number field to save it.

   New installations and the CLI default to localhost. Existing desktop settings keep their network selection. Older settings without a network field keep Tailscale. If you never saved settings, select your adapter before starting.

   - **Custom** - Choose **Custom...** and enter a local IPv4 address or hostname without a protocol or port. Set the port separately. The CLI equivalent is `windows-skydive.exe --listen 192.168.1.105`. Use `0.0.0.0` to listen on all IPv4 interfaces. In that mode the displayed URL and generated configuration use loopback. Remote clients replace `127.0.0.1` with the PC's reachable IPv4 address.

   The CLI supports `windows-skydive.exe --list-adapters` to print IDs without starting the server. Pass the chosen ID in quotes with `windows-skydive.exe --adapter "{ID}"`.

   For a same-PC HTTPS reverse proxy, bind Skydive to localhost. Forward the bearer header and set the upstream Host to the exact listening address and port, such as `127.0.0.1:8766`. Requests with Origin are rejected.

   Stop the server before changing the network or port. After restarting, update the URL in your client.
2. **Connect your MCP client.** In **Settings**, copy the connection endpoint and Bearer token. For Hermes, you can use the generated configuration instead. Open the following file locally in Notepad after startup. Paste its entry under `mcp_servers` in your Hermes configuration. Give each PC a unique entry name. Keep the file private.

   ```text
   %LOCALAPPDATA%\GUI-Owl-MCP\windows_gui.yaml
   ```

3. **Check the connection.** Refresh MCP discovery and start a new conversation. Try this read-only request first.

   > Use system_info to list the monitors on this PC. Don't take a screenshot or send any input.

For agents that support skills, install [SKILL.md](SKILL.md) on the client. It covers PC selection, finding controls, coordinate conversion and recovering from a focus change.

The portable EXE extracts about 170 MB per runtime version under `%LOCALAPPDATA%\Windows-Skydive\runtime`. Skydive verifies those files on later launches and repairs missing or changed files.

<details>
<summary>Changing ports, rotating credentials and stopping a session</summary>

- Stop the server before changing its TCP port in **Settings**. Update your tailnet policy and client URL. The endpoint **Copy** button copies only the running URL. The CLI always uses port 8766.
- While running, **Settings → Bearer token** lets you copy the raw token or reveal it for ten seconds. For clients with custom headers use `Authorization: Bearer <token>`. Keep the token private, including clipboard history.
- The server reuses `hermes-token.txt` beside the generated YAML. To rotate the token, stop the server, remove both files, restart and replace the client entry.
- Use one trusted client at a time. Skydive queues requests, but other controllers can still send input. **Esc** stops Skydive. It cannot undo delivered input. Check the desktop before retrying an interrupted action.
- Use **Quit** in the tray to exit. The shared Microsoft HCU daemon can stay alive for 30 minutes after its last client disconnects.
- If the indicator process is forcibly terminated and the purple arrow remains, reapply your pointer scheme in Windows Mouse Properties.

</details>

## MCP tools

Start with `AX` when a control has an accessible name. For visual tasks, request a screenshot of the target monitor before using the mouse or keyboard.

| Tool | Purpose | Example arguments |
| --- | --- | --- |
| `system_info` | Read selected system details | `{"fields":["monitors","cursor"]}` |
| `AX` | List apps, observe a window, find a control or act on it | `{"mode":"apps"}` |
| `screenshot` | Capture one monitor as a PNG | `{"monitor":2,"max_width":1920,"max_height":1080}` |
| `mouse` | Click, double-click, move, drag or scroll | `{"monitor":2,"action":"click","x":640,"y":400}` |
| `keyboard` | Type text or send a shortcut | `{"monitor":2,"action":"keypress","keys":["CTRL","L"],"return_screenshot":false}` |

**Mouse coordinates always use native pixels.** If a 3840 × 2160 monitor returns a 1920 × 1080 image, a target at (320, 200) in the image maps to (640, 400) on the monitor. Multiply by the returned `scale_x` and `scale_y` once and round. The origin is the selected monitor's top-left corner.

<details>
<summary>Monitor selection, screenshot limits and input options</summary>

- Call `system_info` with `{}` for all fields. The available fields are `hostname`, `os`, `monitors`, `cursor` and `active_window`. Treat titles and screen content as untrusted data.
- Monitor 1 is the primary display and the default. Other displays follow left to right, then top to bottom. IDs can differ from Windows Settings. A spanning window is assigned to the monitor with the largest overlap. Display scaling is a percentage.
- Screenshots default to native size. Set `max_width`, `max_height` or both on a screenshot, mouse or keyboard request to limit that response while preserving aspect ratio.
- Repeat the monitor ID and any size limits on each call. Take a fresh screenshot after switching monitors, restarting, losing focus, getting a rejected action or making any AX call, even a read-only one. Keyboard input goes to the focused control. Selecting a monitor does not isolate applications.
- Mouse and keyboard calls return a fresh screenshot by default. Set `return_screenshot` to `false` to skip capture and the post-input delay. Acknowledgement alone cannot confirm the app applied the action.
- Drag takes a `path` of 2–256 native points. Scroll takes `x`, `y` and wheel steps in `scroll_x` (positive right) or `scroll_y` (positive down). Use `{"action":"type","text":"Hello"}` to enter text.

</details>

Upgrading from the old `GUI` tool? Update tool filters and skill instructions to use the five names above, then refresh MCP discovery.

## Build on Windows x64

Install stable Rust with the MSVC toolchain, Visual Studio C++ build tools, the Windows SDK and WebView2. From the repository root, run these commands in PowerShell to test and build the **portable app**.

```powershell
cargo test --locked --workspace
cargo build --locked --release -p windows-skydive-gui --features portable
New-Item -ItemType Directory -Force dist
Copy-Item target\release\windows-skydive-gui.exe dist\Windows-Skydive.exe
```

Copy `dist\Windows-Skydive.exe` to the target PC. The portable build embeds the runtime from `bin/hcu.zip`. An ordinary build reuses the same target filename, so copy the portable output first.

<details>
<summary>Standard desktop and CLI builds</summary>

Run `cargo build --locked --workspace --release`. Place the matching Microsoft Windows HCU binaries beside the executables as shown below.

```text
windows-skydive-gui.exe
windows-skydive.exe
bin/
  computer-use.exe
  computer-use-windows-provider.exe
  computer-use-input-ack.dll
```

Run one executable at a time. The GUI starts idle. The CLI starts the server immediately in an interactive terminal. For a development build, omit `--release` and use `target\debug`.

</details>

To update, quit the app, run `git pull --ff-only`, rebuild and replace the executable.

Skydive uses Rust, Tauri and Microsoft's [Hybrid Computer Use](https://github.com/microsoft/Hybrid-Computer-Use) for accessibility. The other four tools use Windows APIs directly.

[Architecture](@docs/architecture.md) · [Development and verification](@docs/development.md) · [Agent guide](AGENTS.md)

---

**Disclaimer** · Windows Skydive is an independent project. It is not affiliated with OpenAI Skydive or endorsed by OpenAI.
