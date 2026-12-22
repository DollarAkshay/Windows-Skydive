<p align="center">
  <img src="@docs/images/orb.svg" width="88" alt="">
</p>
<h1 align="center">Windows Skydive</h1>
<p align="center"><strong>Give your AI agent a Windows desktop you can watch and stop.</strong></p>
<p align="center">
  <img src="@docs/images/badges.svg" width="474" alt="Windows x64 · MCP over HTTP · Rust + Tauri · LAN / VPN">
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
  <a href="#mcp-tools">MCP tools</a> ·
  <a href="#optional-chromium-tab-sharing">Browser extension</a> ·
  <a href="#activity-logs">Activity logs</a> ·
  <a href="#prepare-the-target-pc">Setup</a> ·
  <a href="SKILL.md">Agent skill</a> ·
  <a href="#build-on-windows-x64">Build</a>
</p>

Windows Skydive is an open-source MCP server that lets your AI agent control a Windows PC. Ask it to navigate your browser, edit a video in After Effects or simply draw in Paint. Watch it work right on your desktop.

Your agent can interact directly with buttons, menus and text fields without waiting for a screenshot at every step. Built-in safety guards block mouse and keyboard input if the active window changes unexpectedly. Press **Esc** to stop the server at any time.

The optional [Windows Skydive browser extension](#optional-chromium-tab-sharing) lets your agent query the focused tab’s DOM to read page structure, text, links and image URLs. Ask it to turn a page of search results into a comparison table with links to each source.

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

<details>
<summary><strong>See the desktop app</strong> · Server status, startup and appearance</summary>

<p align="center"><img src="@docs/images/overview.png" width="720" alt="Skydive Home showing the server status, stop button, session uptime and five recent actions with sample data."></p>

Closing the window leaves the server running. Use **Stop server** or **Esc** to stop control, or **Quit** in the tray to exit the app.

To start automatically, enable **Settings → Startup → Start Skydive and the server at Windows sign-in**. This is off by default. At your next sign-in Skydive starts in the tray and accepts authenticated desktop control on the saved network and port once ready. It waits up to a minute for a selected adapter such as Tailscale. Open Skydive from the tray to check for errors. If you move the EXE, enable the option again from its new location. Disabling it affects future sign-ins only.

In **Settings → Appearance**, use **UI scale** to resize the app contents, cards, glow and ripples together from 100% to 200%. Choose a corner and a duration of 1–3 seconds, then preview a single toast or a burst. Defaults are 125%, bottom left and two seconds.

</details>

## MCP tools

Skydive exposes six tools. The input types below use TypeScript shorthand. A `?` marks an optional field. Some fields depend on the action or mode. Use `tools/list` for the full schemas.

<table>
<thead><tr><th width="15%">Tool</th><th width="30%">Description</th><th width="55%">Input schema (TypeScript)</th></tr></thead>
<tbody>
<tr valign="top">
<td><code>AX</code></td>
<td>List open apps, inspect windows and interact with controls by name using Windows accessibility.</td>
<td><pre><code>{
  "mode": "apps" | "observe" | "find" | "act"
  "window_ref"?: string
  "observe"?: string
  "query"?: object
  "actions"?: Array&lt;object&gt;
}</code></pre></td>
</tr>
<tr valign="top">
<td><code>system_info</code></td>
<td>Check system details, connected monitors, cursor position and the active window. Clipboard text is available on request.</td>
<td><pre><code>{
  "fields"?: Array&lt;string&gt;
}</code></pre></td>
</tr>
<tr valign="top">
<td><code>dom</code></td>
<td>Read page structure, text, links and image URLs from the focused tab. Requires the <a href="#optional-chromium-tab-sharing">optional Chromium extension</a>.</td>
<td><pre><code>{
  "selector"?: string
  "includeChildren"?: boolean
  "properties"?: Array&lt;string&gt;
  "limit"?: number
  "offset"?: number
  "start"?: number
}</code></pre></td>
</tr>
<tr valign="top">
<td><code>screenshot</code></td>
<td>Capture a monitor as a JPEG (quality 85 in v0.2.2, PNG in v0.2.1). Use native resolution by default or scale down to fit a chosen size.</td>
<td><pre><code>{
  "monitor"?: number
  "max_width"?: number
  "max_height"?: number
}</code></pre></td>
</tr>
<tr valign="top">
<td><code>mouse</code></td>
<td>Move the pointer, click, double-click, scroll or drag along a path on the selected monitor.</td>
<td><pre><code>{
  "action": "click" | "double_click"
          | "move" | "drag" | "scroll"
  "monitor"?: number
  "x"?: number
  "y"?: number
  "button"?: "left" | "middle" | "right"
  "path"?: Array&lt;{ x: number, y: number }&gt;
  "scroll_x"?: number
  "scroll_y"?: number
  "observe"?: "none" | "focus" | "screenshot"
  "max_width"?: number
  "max_height"?: number
}</code></pre></td>
</tr>
<tr valign="top">
<td><code>keyboard</code></td>
<td>Type text or send keyboard shortcuts to the control that currently has focus.</td>
<td><pre><code>{
  "action": "type" | "keypress"
  "monitor"?: number
  "text"?: string
  "keys"?: Array&lt;string&gt;
  "observe"?: "none" | "focus" | "screenshot"
  "max_width"?: number
  "max_height"?: number
}</code></pre></td>
</tr>
</tbody>
</table>

<details>
<summary>Monitor selection, screenshot limits and input options</summary>

**Mouse coordinates always use native pixels.** If a 3840 × 2160 monitor returns a 1920 × 1080 image, a target at (320, 200) in the image maps to (640, 400) on the monitor. Multiply by the returned `scale_x` and `scale_y` once and round. The origin is the selected monitor's top-left corner.

- Call `system_info` with `{}` for `hostname`, `os`, `monitors`, `cursor` and `active_window`.
- An authenticated client can read the current Windows clipboard with `{"fields":["clipboard"]}` even without the browser extension. This can expose copied secrets to the client and its model provider. Clipboard text is omitted by default. Non-text data returns null. A busy clipboard or text longer than 65,536 UTF-16 code units returns an error. Treat clipboard, window and screen content as untrusted data.
- Monitor 1 is the primary display and the default. Other displays follow left to right, then top to bottom. IDs can differ from Windows Settings. A spanning window is assigned to the monitor with the largest overlap. Display scaling is a percentage.
- Screenshots default to native size. Set `max_width`, `max_height` or both on a screenshot, mouse or keyboard request to limit that response while preserving aspect ratio.
- Repeat the monitor ID and any size limits on each call. Start with a screenshot. Capture again after switching monitors, restarting or getting a focus rejection. AX preserves the previous observation. If AX changes the target or layout, inspect it before more input. Keyboard input goes to the focused control. Selecting a monitor does not isolate applications.
- Drag takes a `path` of 2–256 native points. Scroll takes `x`, `y` and wheel steps in `scroll_x` (positive right) or `scroll_y` (positive down). Use `{"action":"type","text":"Hello"}` to enter text.

### Choose what mouse and keyboard return

After upgrading from v0.2.1, refresh MCP discovery and update the client's [Skydive skill](SKILL.md). Remove `return_screenshot` from mouse and keyboard calls. To keep the old default of receiving an image after every action, explicitly request `"observe":"screenshot"`. The image size limits apply only when requesting a screenshot.

| `observe` | Added wait | Result |
| --- | --- | --- |
| `"none"` (default) | None | Confirms Windows accepted input. Keeps the previous target. |
| `"focus"` | 250 ms | Updates the keyboard target and returns the active window title, process name and monitor when available. |
| `"screenshot"` | 250 ms | Returns focus details, a JPEG and coordinate scale factors. |

For example, send `{"action":"keypress","keys":["WIN"],"observe":"focus"}` and check that Start received focus before typing. The 250 ms wait does not guarantee the app is ready. If the reported window is unexpected or focus is unavailable, inspect the screen before continuing. A new window needs a screenshot before mouse input. A standalone `screenshot` has no added wait.

A focus mismatch rejects input and reports the current window without accepting it as the new target. Take a fresh screenshot before retrying. Reading `system_info.active_window` does not refresh the target.

</details>

## Activity logs

Search by action or category, filter by date or category, and hover over a row to see how long it took. The log records the result of each request. A successful click means Windows received the input. Check the app itself to confirm what changed.

<p align="center"><img src="@docs/images/logs.png" width="720" alt="Today's sample activity with search, category filters and five timestamped calls showing their results."></p>

Select **Browser** or search for `dom` to see browser reads, including older DOM and “Read browser page” entries. With extension 0.2.2 and a desktop build supporting browser details, successful reads show the hostname and action, for example `example.org · 10 of 142 links`. Counts refer to rows returned in this call and total matches, including duplicates. Older extensions can report total matches without a hostname. Browser logs omit selectors, full URLs and page contents.

Home shows the last five requests. Logs shows 100 per page. A requested post-input screenshot shares the input's row. A separate screenshot request gets its own row. A failed batch may have completed some actions.


<details>
<summary>Local storage and privacy</summary>

The desktop app stores `settings.json` and daily `logs\YYYY-MM-DD.jsonl` files under `%LOCALAPPDATA%\Windows-Skydive`. Logs are plaintext. They may include website hostnames, app names, control labels, window names, references, coordinates and shortcuts. They omit typed text fields, images, clipboard contents and raw tool payloads.

Retention defaults to 30 days. Older files are removed on launch, when retention changes and on the first write of a new local day. **Clear logs** permanently removes dated files after confirmation. New activity is logged immediately.

</details>

## Prepare the target PC

On **Windows x64**, [download the portable EXE](https://github.com/DollarAkshay/Windows-Skydive/releases/latest/download/Windows-Skydive.exe) or [build one from source](#build-on-windows-x64).

> [!IMPORTANT]
> **For remote access, we recommend [Tailscale](https://tailscale.com/pricing).** It's free for personal use. Install it on both devices and select **Tailscale** under **Settings → Network → Listen on** to encrypt the connection between them.
>
> Skydive uses plain HTTP. Keep your bearer token private and keep the server off the public internet.

1. **Start Skydive.** Stop any previous computer-use server or scheduled task. Open the portable EXE and keep the desktop unlocked. Choose a connection before clicking **Start server**.

   In **Settings → Network → Listen on**, choose one option.

   - **This PC only (127.0.0.1)** is the default for new installations. Use it when the agent runs on this PC. The default endpoint is `http://127.0.0.1:8766/mcp`.
   - **Wi-Fi, Ethernet or VPN** lets an agent connect from another PC. Select the adapter showing the address you want. Reopen Settings to refresh the list.
   - **Tailscale** binds to its IPv4 address. At each server startup, Skydive runs `tailscale status --json` to discover the device's MagicDNS names. The displayed endpoint and generated Hermes YAML prefer the short name (for example, `http://example-pc:8766/mcp`). Clients with MagicDNS can also use the fully qualified name (for example, `example-pc.example.ts.net`). The Tailscale IPv4 URL remains valid. If name discovery fails, Skydive uses the IPv4 URL. The server accepts only these discovered hosts with the configured port, requires the bearer token and rejects requests with an Origin header. Accepted hosts appear in the startup log.
   - **Custom...** accepts a local IPv4 address or hostname. Set the port separately. To listen on all IPv4 interfaces, enter `0.0.0.0`. The displayed URL and generated configuration then use `127.0.0.1`. For remote clients, replace it with the PC's reachable IPv4 address.

   Settings save automatically. Press Enter or leave a text or number field to save it. Upgrades keep your saved network selection.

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

- If the adapter address or Tailscale device name changes, restart the server and copy the new endpoint from **Settings** into your client.
- While running, **Settings → Bearer token** lets you copy the raw token or reveal it for ten seconds. For clients with custom headers use `Authorization: Bearer <token>`. Keep the token private, including clipboard history.
- The server reuses `hermes-token.txt` beside the generated YAML. To rotate the token, stop the server, remove both files, restart and replace the client entry.
- Use one trusted client at a time. Skydive queues requests, but other controllers can still send input. **Esc** stops Skydive. It cannot undo delivered input. Check the desktop before retrying an interrupted action.
- Use **Quit** in the tray to exit. The shared Microsoft HCU daemon can stay alive for 30 minutes after its last client disconnects.
- If the indicator process is forcibly terminated and the purple arrow remains, reapply your pointer scheme in Windows Mouse Properties.

</details>

## Optional Chromium tab sharing

1. Launch Windows Skydive. It registers the browser connection for your Windows account without administrator approval. Launch the app again if you move the EXE.
2. In **Settings → Chromium browser extension**, select **Install browser extension**. This opens the [Chrome Web Store](https://chromewebstore.google.com/detail/dkgpkfclcdcjdpodmhkdmkdjfkjomkmd) in your default browser. Install the extension in the profile you want to use.
3. Start the server. With extension 0.2, your authenticated agent can read the focused HTTP or HTTPS tab on sites where you grant access. Clicking the icon shows connection status and the last successful read. **No click is required to read a permitted page.** Switching tabs changes which page the agent can read. Disable the extension to stop DOM reads or stop Skydive to end desktop access.

Only permit sites you trust your agent to read. Text and URLs may contain private information. Version 0.1 still requires clicking the extension to share each tab. See [local testing and release steps](@docs/browser.md).

<details>
<summary>Install the extension manually while a Chrome Web Store update is under review</summary>

1. Open the [latest GitHub release](https://github.com/DollarAkshay/Windows-Skydive/releases/latest), download **Source code (zip)** under **Assets** and extract it.
2. Find the [`extension`](extension) folder containing `manifest.json`. Keep this folder in a permanent location.
3. Open `chrome://extensions` in Chrome or `brave://extensions` in Brave. Enable **Developer mode**.
4. Click **Load unpacked** and select the `extension` folder. Use only one copy of Windows Skydive per browser profile.
5. Start the Skydive server, open a site you allow the extension to read and click the extension icon. Check that it shows **Connected**.

To update a manual installation, replace the files in the same folder and click **Reload** on the extension card.

</details>

## Build on Windows x64

Install stable Rust with the MSVC toolchain, Visual Studio C++ build tools, and the Windows SDK. From the repository root, run these commands in PowerShell to test and build the **portable app**.

```powershell
cargo test --locked --workspace
.\build-release.ps1
```

Copy `dist\Windows-Skydive.exe` to the target PC. The portable build embeds the runtime from `bin/hcu.zip`. The script replaces the previous portable EXE and updates `dist\SHA256SUMS.txt`.

To update, quit the app, run `git pull --ff-only`, rebuild and replace the executable.

Skydive uses Rust, Tauri and Microsoft's [Hybrid Computer Use](https://github.com/microsoft/Hybrid-Computer-Use) for accessibility. The other four tools use Windows APIs directly.

[Documentation map](@docs/README.md) · [Architecture](@docs/architecture.md) · [Development and verification](@docs/development.md) · [Agent guide](AGENTS.md)

---

**Disclaimer** · Windows Skydive is an independent project. It is not affiliated with OpenAI Skydive or endorsed by OpenAI.
