# Browser integration

[Operator setup](../README.md#optional-chrome-tab-sharing) · [Request flow](architecture.md#protocol-behavior) · [Store listing draft](web-store.md)

## Test the unpacked extension

1. Quit the previous tray app and launch `dist/Windows-Skydive.exe`. Use **Set up extension** if the native host is missing or the EXE moved. Start the server.
2. In a test profile, enable Developer mode in `brave://extensions` or `chrome://extensions`. Load the unpacked `extension` folder, or click Reload on its existing card. The manifest public key keeps the published ID. Use only one copy per profile.
3. Review the HTTP and HTTPS site permissions. Focus an allowed regular page and open the popup. Expect Connected and the domain. Call `dom` with `{"selector":"a[href]","properties":["href"],"limit":3}`. Check the last-read summary. Switch tabs and verify the next read follows focus. Close the popup before running a read.
4. Stop the server and expect Offline. Start it again and allow a few seconds to reconnect. The helper checks the local pipe every two seconds while waiting. If the popup says Setup required, rerun setup. If it says Unavailable, verify the registered EXE is the updated build.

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

The browser matches all elements in document order. Use 1–100 matches per call (default 30). Offset counts matches from zero. The first line gives the total match count and a `next` object or null. Keep the same query and replace both pagination fields with the fields in `next`. For example, `{"offset":2,"start":11500}` resumes inside the third match. Concatenate partial results before parsing a long JSON row. A response contains at most 11,500 UTF-16 units of page data plus the first line. Each call reads the live document. Restart a query if the page changes.

`includeChildren` defaults to true and controls only HTML output. With `properties`, each row contains just the requested fields from the matched element. See the [field list](../src/dom.rs). The image URL uses currentSrc with src as fallback. The output can include private URLs.

The snapshot omits scripts, styles, hidden attributes' subtrees, form values and some embedded content. It keeps selected attributes and normalizes whitespace. It does not traverse frames or shadow roots. The extension cannot load missing posts, read CSS backgrounds or guarantee a remote client can fetch a URL.

## Build and distribute

1. From the repository root run `node --test tests/browser-worker.cjs`, open [the synthetic HTML test](../tests/dom.html) and check for DOM_TEST_PASS. Run `cargo test --locked --workspace`.
2. Use `Compress-Archive -Path extension/manifest.json,extension/*.js,extension/icon*.png,extension/popup.html,extension/popup.css -DestinationPath dist/Windows-Skydive-Chrome.zip -Force`. Check that manifest.json is at the ZIP root. Run `tests/browser-host.ps1` with PowerShell 7.4+ after building to exercise synthetic native messages. Keep the [privacy policy](../extension/PRIVACY.md) outside the ZIP.
3. Use the existing Windows Skydive item `dkgpkfclcdcjdpodmhkdmkdjfkjomkmd` in the [Chrome Web Store Developer Dashboard](https://chrome.google.com/webstore/devconsole). Check that it matches `EXTENSION_ID` in [chrome.rs](../desktop/src/chrome.rs). Creating another item changes the ID.
4. Run `.\build-release.ps1`. The EXE is in `dist/Windows-Skydive.exe`.
5. Verify on an authorized test PC with a matching extension ID before submission. Test the native host, sharing, queries and disconnection. Add accurate screenshots, a hosted privacy policy and reviewer instructions for obtaining the compatible EXE. Publish only after review and approval. For updates, increase manifest.version and upload to the same item.

## What setup changes

**Set up extension** checks standard installation folders under Program Files and Local AppData. It writes `%LOCALAPPDATA%\Windows-Skydive\browser-host.json` and registers that path in each of the current user's Google Chrome, Microsoft Edge and Chromium native host keys. The [host manifest](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging) allows only this build’s store ID.

For detected Chrome or Brave, the EXE requests [Chrome registration](https://developer.chrome.com/docs/extensions/how-to/distribute/install-extensions#registry). For Edge it uses [Microsoft's registry path](https://learn.microsoft.com/en-us/microsoft-edge/extensions/developer-guide/alternate-distribution-options) with the Chrome Web Store update URL. One elevated helper runs only these registrations, then exits. Approve the extension separately in each browser. [Brave's Chrome key behavior](https://github.com/brave/brave-browser/issues/37939) may change. If no prompt appears or you decline elevation, use the store link in Settings. Opera, Opera GX, Vivaldi and standalone Chromium detection only supplies a manual fallback. Test native messaging on each browser before claiming support.

To undo setup, remove the extension in the browser. Remove only the Skydive entries under `HKCU\Software\{browser}\NativeMessagingHosts\dev.dollarakshay.skydive` for `Google\Chrome`, `Microsoft\Edge` and `Chromium`, then the host manifest. Machine registration uses the 32-bit view of `HKLM\Software\{browser}\Extensions\{item ID}` for Google Chrome and Microsoft Edge.
