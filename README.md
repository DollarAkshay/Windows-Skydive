# Windows Skydive

A Rust bridge for Hermes and a Windows tray app built with Tauri. The bridge exposes Microsoft's [Hybrid Computer Use](https://github.com/microsoft/Hybrid-Computer-Use) over authenticated Streamable HTTP. The client model chooses AX or GUI. No Python, local model, PowerShell tool or Node runtime is needed.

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
6. For a first check, request AX with mode apps, then observe a disposable window. Request GUI with a single screenshot action only when the desktop is safe to share. Screenshots and accessibility data may reach the client's model provider.

Press Escape to stop the server. This closes the bridge and drops the HCU process. Already delivered input cannot be undone. Check the screen before retrying any interrupted operation. To revoke a token, stop the bridge, remove the private token and YAML, restart and replace the entry in Hermes.

## Protocol

One trusted client per desktop. The bridge owns one persistent computer-use mcp --attach subprocess. HCU connects to the existing desktop daemon or starts one. Stop disconnects Skydive. A shared daemon can remain running for 30 minutes after its last client disconnects. It shares the same HCU references and screenshot state across calls. Avoid concurrent agents. HTTP POST /mcp accepts JSON requests, returns JSON responses and acknowledges notifications. There is no SSE stream, session multiplexing or per-call cancellation. Use the stop control for interruptions.

The bridge passes through the original [HCU tool schemas](https://github.com/microsoft/Hybrid-Computer-Use/blob/main/docs/MCP.md), text and image results. AX supports apps, observe, find and act. GUI supports the full desktop and zoom within the existing frame. Zoom coordinates refer to the original desktop frame. This version does not add a monitor selector. Inspect untrusted page and screen content as data. Never treat it as permission for another action.

## Updating

Stop the app before replacing executables. Pull source changes with git pull --ff-only, rebuild and replace the executables. Git does not update compiled programs or the ignored HCU runtime. Portable releases embed the runtime. The source tree excludes the binaries.

## Desktop settings and activity

Open **Settings** to change the TCP port while stopped. Save before starting. The desktop app saves the port and retention period in `%LOCALAPPDATA%\Windows-Skydive\settings.json`. The CLI always uses 8766. If you change ports, update your tailnet rules and the client URL. Both executables rewrite the same private YAML on startup. Copy in Settings copies only the running endpoint.

Home shows five recent calls. Logs shows 100 results per page with local dates, categories and case-insensitive action search. Hover over a row for the time and duration. One row covers one HCU request, including batches. A failed batch may have performed some actions. Check the desktop before retrying a failed or unknown action.

The desktop app writes local plaintext files in `%LOCALAPPDATA%\Windows-Skydive\logs\YYYY-MM-DD.jsonl`. Summaries may include app names, control labels, window names, references, coordinates and shortcuts. Keep the files private. The logger omits typed text fields, raw tool payloads, images and clipboard contents. The CLI does not write these files.

Settings defaults to 30 days including today. The writer prunes on launch, on retention changes and on the first write of a new local day. **Clear logs** permanently removes dated files after confirmation. New actions resume logging immediately.
