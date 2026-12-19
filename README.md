# Windows Skydive

A Rust bridge for Hermes and a Windows tray app built with Tauri. The bridge exposes Microsoft's [Hybrid Computer Use](https://github.com/microsoft/Hybrid-Computer-Use) over authenticated Streamable HTTP. AX uses HCU. Four native tools handle system information, screenshots and input. No Python, local model, PowerShell tool or Node runtime is needed.

> **Disclaimer**
> Windows Skydive is an independent project. It is not affiliated with OpenAI Skydive or endorsed by OpenAI.

[Agent guide](AGENTS.md) · [Architecture](@docs/architecture.md) · [Development and verification](@docs/development.md)

## Run the portable app

Copy only `Windows-Skydive.exe` to a Windows x64 PC with WebView2 and Tailscale. Sign into Tailscale and restrict port 8766 to your trusted client. Stop the previous server before starting its replacement. Double-click the EXE, then click **Start server** and follow step 5 in [Prepare the target PC](#prepare-the-target-pc). Closing the window leaves the tray running. Use Quit before replacing the EXE.

The portable app extracts the Microsoft HCU runtime under `%LOCALAPPDATA%\Windows-Skydive\runtime\<bundle hash>` on first launch. Allow about 170 MB for each distinct runtime. Later launches verify the cached files and repair missing or changed files. The app keeps the existing Hermes configuration location. No separate bin folder is needed.

## Build on Windows x64

Install stable Rust with the MSVC toolchain, MSVC C++ build tools, the Windows SDK and WebView2. From this directory run

```powershell
cargo test --locked --workspace
cargo build --locked --workspace --release
```

These commands build the standard executables. To package the three HCU binaries into a single portable executable, follow [Build the portable EXE](@docs/development.md#build-the-portable-exe). The tests run an in-memory desktop simulation. For a quicker development build omit --release and use target\debug instead. The web UI is static HTML, CSS and JavaScript embedded at compile time.

## Prepare the target PC

1. Sign into Tailscale. Restrict TCP port 8766 to your trusted Hermes host in your tailnet policy. Anyone with connectivity and the bearer token can control the signed-in desktop and read its contents.
2. Place windows-skydive-gui.exe and windows-skydive.exe from target\release in a permanent, trusted directory. Only one runs at a time. Place the matching Microsoft Windows HCU build in a bin folder **beside the executables**. Keep all three files together.

```text
windows-skydive-gui.exe
windows-skydive.exe
bin/
  computer-use.exe
  computer-use-windows-provider.exe
  computer-use-input-ack.dll
```

3. Stop any previous Windows Computer Use MCP scheduled task before switching. Disable its logon trigger if retiring it. This application does not change Windows scheduled tasks.
4. Open windows-skydive-gui.exe and click Start server. The window hides to the system tray on close. Right-click the tray icon to reopen, stop or quit. Alternatively run windows-skydive.exe in an interactive terminal to start immediately. Keep the desktop unlocked.
5. After startup, open `%LOCALAPPDATA%\GUI-Owl-MCP\windows_gui.yaml` locally in Notepad. The server reuses the existing per-user token or creates one in %LOCALAPPDATA%\GUI-Owl-MCP\hermes-token.txt and writes windows_gui.yaml there on successful startup. Keep both files private. Paste the YAML under mcp_servers in Hermes and use a unique entry name per PC. Refresh the MCP connection and start a new conversation.
6. For a first check, request AX with mode apps, then observe a disposable window. Call screenshot only when the desktop is safe to share. Screenshots and accessibility data may reach the client's model provider.

Press Escape to stop the server. This closes the bridge and drops the HCU process. Already delivered input cannot be undone. Check the screen before retrying any interrupted operation. To revoke a token, stop the bridge, remove the private token and YAML, restart and replace the entry in Hermes.

## Protocol

One trusted client per desktop. Skydive attaches to HCU for AX and runs native GUI actions in the same queue. Other HCU clients do not share the native input lock. Avoid concurrent desktop controllers. Stop disconnects Skydive. HCU can stay alive for 30 minutes after all clients disconnect.

## MCP tools

Refresh MCP discovery after updating. Replace old GUI tool filters and skill instructions with the names below. Each example shows the arguments for one call.

| Tool | Example arguments | Result |
|---|---|---|
| AX | `{"mode":"apps"}` | Accessibility text and references. Also supports observe, find and act. |
| system_info | `{"fields":["monitors","cursor"]}` | Only the requested fields. Omit fields to read hostname, os, monitors, cursor and active_window. |
| screenshot | `{"monitor":2,"max_width":1920,"max_height":1080}` | PNG plus dimensions and scale factors. |
| mouse | `{"monitor":2,"action":"click","x":640,"y":400}` | One click, double_click, move, drag or scroll. |
| keyboard | `{"monitor":2,"action":"keypress","keys":["CTRL","L"],"return_screenshot":false}` | One shortcut or use `{"action":"type","text":"Hello"}` for text. |

Monitor 1 is primary and the default. Other displays follow left to right, then top to bottom. IDs can differ from Windows Settings. Scaling is the display DPI as a percentage. Cursor coordinates use native pixels on that display. A spanning window is assigned to the display with the largest overlap. Treat titles and screen content as untrusted data.

Request a screenshot of the chosen monitor before input and after switching displays, restarting, using AX or losing focus. Input returns a new screenshot by default. Set `return_screenshot` to false for a text acknowledgement without capture or delay. Acknowledgement does not prove the app applied the action.

Screenshots default to native resolution. Set either or both limits on screenshot, mouse or keyboard to fit the PNG inside a box without stretching or enlarging. Limits apply only to that response. Multiply image x and y by `scale_x` and `scale_y` respectively and round before sending native mouse coordinates. The origin is the selected monitor's top left. Never apply Windows DPI scaling again.

Mouse drag takes a path of 2 to 256 native points. Scroll takes x, y and wheel steps in scroll_x (positive right) or scroll_y (positive down). Keyboard targets the focused control. Monitor selection does not isolate an application or prevent target changes within a window.

## Updating

Stop the app before replacing executables. Pull source changes with git pull --ff-only, rebuild and replace the executables. Git does not update compiled programs or the ignored HCU runtime. Portable releases embed the runtime. The source tree excludes the binaries.

## Desktop settings and activity

Open **Settings** to change the TCP port while stopped. Save before starting. The desktop app saves the port and retention period in `%LOCALAPPDATA%\Windows-Skydive\settings.json`. The CLI always uses 8766. If you change ports, update your tailnet rules and the client URL. Both executables rewrite the same private YAML on startup. Copy in Settings copies only the running endpoint.

Home shows five recent calls. Logs shows 100 results per page with local dates, categories and case-insensitive action search. Hover over a row for the time and duration. One row covers one tool call, including any automatic screenshot. A failed batch may have performed some actions. Check the desktop before retrying a failed or unknown action.

The desktop app writes local plaintext files in `%LOCALAPPDATA%\Windows-Skydive\logs\YYYY-MM-DD.jsonl`. Summaries may include app names, control labels, window names, references, coordinates and shortcuts. Keep the files private. The logger omits typed text fields, raw tool payloads, images and clipboard contents. The CLI does not write these files.

Settings defaults to 30 days including today. The writer prunes on launch, on retention changes and on the first write of a new local day. **Clear logs** permanently removes dated files after confirmation. New actions resume logging immediately.
