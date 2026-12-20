# Browser integration

[Operator setup](../README.md#optional-chrome-tab-sharing) · [Request flow](architecture.md#protocol-behavior) · [Store listing draft](web-store.md)

## Query the shared tab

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
2. Use `Compress-Archive -Path extension/manifest.json,extension/*.js,extension/icon*.png -DestinationPath dist/Windows-Skydive-Chrome.zip -Force`. Check that manifest.json is at the ZIP root. Keep the [privacy policy](../extension/PRIVACY.md) outside the ZIP.
3. Upload the ZIP as a draft in the [Chrome Web Store Developer Dashboard](https://chrome.google.com/webstore/devconsole). Record the assigned item ID. Choose **Unlisted** for link-based installation. See Google's [publishing steps](https://developer.chrome.com/docs/webstore/publish) and [distribution settings](https://developer.chrome.com/docs/webstore/cws-dashboard-distribution).
4. Set `$env:SKYDIVE_CHROME_EXTENSION_ID` to that 32-letter ID in PowerShell. Run `cargo build --locked --release -p windows-skydive-gui --features portable`. The EXE is in `target/release/windows-skydive-gui.exe`. The release workflow reads the repository variable of the same name. A missing ID leaves setup disabled.
5. Verify on an authorized test PC with a matching extension ID before submission. Test the native host, sharing, queries and disconnection. Add accurate screenshots, a hosted privacy policy and reviewer instructions for obtaining the compatible EXE. Publish only after review and approval. For updates, increase manifest.version and upload to the same item.

## What setup changes

**Copy store link** copies the individual listing URL. **Register Chrome extension** uses the [Chrome external extension mechanism](https://developer.chrome.com/docs/extensions/how-to/distribute/install-extensions#registry). It asks Windows to elevate reg.exe and sets update_url under the 32-bit view of HKLM\Software\Google\Chrome\Extensions\<item ID>. This affects all users. Chrome still decides whether to offer installation.

**Set up native host** creates %LOCALAPPDATA%\Windows-Skydive\browser-host.json and points HKCU\Software\Google\Chrome\NativeMessagingHosts\dev.dollarakshay.skydive at it. The [native messaging manifest](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging) allows only this extension ID. No HTTP endpoint is added. Removing the extension in Chrome stops access. To undo setup fully, remove only the Skydive-specific registry entries and host manifest described above, including machine registration if used.
