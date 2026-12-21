# Browser integration

[Operator setup](../README.md#optional-chromium-tab-sharing) · [Request flow](architecture.md#browser-connections) · [Store listing draft](web-store.md)

## Test the unpacked extension

1. Quit the previous tray app and launch `dist/Windows-Skydive.exe`. The desktop app registers the native host automatically. Start the server.
2. In a test profile, enable Developer mode in `brave://extensions` or `chrome://extensions`. Load the unpacked `extension` folder, or click Reload on its existing card. The manifest public key keeps the published ID. Use only one copy per profile.
3. Review the HTTP and HTTPS site permissions. Focus an allowed regular page and open the popup. Expect Connected and the domain. The focus pill reflects browser window focus. The page itself also needs focus for a read. Close the popup and focus the page. Call `dom` with `{"selector":"a[href]","properties":["href"],"limit":3}`. Reopen the popup to check the last-read summary. With extension 0.2.2 and the updated desktop app, check the Browser filter for the hostname and up to three links. Search for the hostname. Confirm that the page path and query are absent. Switch tabs and verify the next read follows focus.
4. With two browsers connected, alternate focus and check that only the focused page answers. The connection stays open in both browsers.
5. Stop the server and expect Offline. Start it again and allow a few seconds to reconnect. The helper checks the local pipe every two seconds while waiting. If the popup says Setup required, restart the desktop app and reopen the popup. If it says Unavailable, verify the registered EXE is the updated build.

## Connection, focus and permissions

The desktop app registers the native host on startup. **Install browser extension** opens the store. The app cannot infer which profiles installed or enabled the extension from the registry. Older builds tried to register a machine-wide installation and offered Repair setup. Those controls and the administrator prompt were removed. Do not cycle registry keys to troubleshoot a disabled extension.

| Popup or tool result | What to check |
| --- | --- |
| Connected and Unfocused | The helper is connected. Bring the target browser forward. Switching windows no longer releases the connection. |
| Connected and Focused | The browser window has focus. Close the popup and focus the document before requesting data. A focused window alone does not establish site access. |
| Restricted | No eligible tab was found. Check for an internal page, extension store, private window or missing site access. |
| Offline or Busy | Check the server and wait for the helper to retry. Verify that only one Skydive server is running. |
| Setup required or Unavailable | Launch the matching desktop build from its permanent location, reopen the popup and check the manifest path below. |
| Last read | The last successful read in this worker, including domain, summary and age. It may refer to a different tab. It is not a history of every request. |

Version 0.1 used `activeTab` after a toolbar click. Versions 0.2.1 and 0.2.2 use `http://*/*` and `https://*/*` host permissions so users can switch sites without clicking each time. Check the browser's extension settings for pending permission approval after an update. The worker checks the focused regular window and active tab. The injected reader checks the origin, visibility and document focus again. The server may send query arguments to an unfocused extension, which rejects the request before reading the page. No background tab selection or arbitrary script input is exposed.

## Query the focused tab

Use the existing Skydive connection and the read-only `dom` tool.

| Arguments | Result |
| --- | --- |
| `{}` | Compact nested HTML starting at the body |
| `{"selector":"main > article","limit":1}` | First matching article with child elements |
| `{"selector":"article","includeChildren":false}` | Each matching article with selected attributes and direct text only |
| `{"selector":"article img","properties":["currentSrc","alt"]}` | One JSON row per image, with the selected URL and alternative text |
| `{"selector":"a[href]","properties":["href","innerText"]}` | Link destinations and visible labels |
| `{"selector":"body","properties":["innerText"]}` | Visible page text, including descendants |

The browser matches all elements in document order. Use 1–100 matches per call (default 30). Offset counts matches from zero. The first line gives the total match count and a `next` object or null. Keep the same query and replace both pagination fields with the fields in `next`. For example, `{"offset":2,"start":25000}` resumes inside the third match. Concatenate partial results before parsing a long JSON row. A response contains at most 25,000 UTF-16 units of page data plus the first line. Each call reads the live document. Restart a query if the page changes.

`includeChildren` defaults to true and controls only HTML output. With `properties`, each row contains just the requested fields from the matched element. See the [field list](../src/dom.rs). The image URL uses currentSrc with src as fallback. The output can include private URLs.

The snapshot omits scripts, styles, hidden attributes' subtrees, form values and some embedded content. It keeps selected attributes and normalizes whitespace. It does not traverse frames or shadow roots. The extension cannot load missing posts, read CSS backgrounds or guarantee a remote client can fetch a URL.

## Build and distribute

1. From the repository root run `node --test tests/browser-worker.cjs`, open [the synthetic HTML test](../tests/dom.html) and check for DOM_TEST_PASS. Run `cargo test --locked --workspace`.
2. Package the extension from the repository root. Keep the [privacy policy](../extension/PRIVACY.md) outside the ZIP.

   ```powershell
   $version = (Get-Content extension/manifest.json -Raw | ConvertFrom-Json).version
   New-Item -ItemType Directory -Force dist | Out-Null
   $zip = "dist/Windows-Skydive-Chrome-v$version.zip"
   Compress-Archive -Path extension/manifest.json,extension/*.js,extension/icon*.png,extension/popup.html,extension/popup.css -DestinationPath $zip -Force
   tar -tf $zip
   ```

   Check that `manifest.json` is at the root. The 0.2.2 archive contains ten runtime files. To test a transferred ZIP, extract it and load the directory containing that manifest. Keep the archive separate from the Windows EXE.
3. Use the existing Windows Skydive item `dkgpkfclcdcjdpodmhkdmkdjfkjomkmd` in the [Chrome Web Store Developer Dashboard](https://chrome.google.com/webstore/devconsole). Check that it matches `EXTENSION_ID` in [chrome.rs](../desktop/src/chrome.rs). Creating another item changes the ID.
4. Run `.\build-release.ps1`. The EXE is in `dist/Windows-Skydive.exe`. Run `./tests/browser-host.ps1` in PowerShell 7.4+ after building. It uses the release binary under `target/release` with simulated browser and server streams.
5. Verify on an authorized test PC with a matching extension ID before submission. Test the native host, sharing, queries and disconnection. Add accurate screenshots, a hosted privacy policy and reviewer instructions for obtaining the compatible EXE. Publish only after review and approval. For updates, increase manifest.version and upload to the same item.

## What startup changes

The desktop UI calls `register_browser_host` when it loads. [chrome.rs](../desktop/src/chrome.rs) writes the current EXE path and allowed extension origin to `%LOCALAPPDATA%\Windows-Skydive\browser-host.json`. It registers that manifest under `HKCU\Software\{browser}\NativeMessagingHosts\dev.dollarakshay.skydive` for `Google\Chrome`, `Microsoft\Edge` and `Chromium`. The CLI and native helper do not register themselves.

**Install browser extension** opens the Chrome Web Store in the default browser. The user chooses where to install it. The app leaves machine-wide installation keys from previous builds untouched.

Remove or disable the extension in a browser profile to stop its reads. To remove the host registration, quit the app and remove only the three Skydive native host keys and the manifest. Launching the desktop app recreates them.
