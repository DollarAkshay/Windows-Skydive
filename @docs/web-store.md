# Windows Skydive

## Update the existing listing

Use the [existing item](https://chromewebstore.google.com/detail/dkgpkfclcdcjdpodmhkdmkdjfkjomkmd) and follow the [versioned ZIP instructions](browser.md#build-and-distribute). Keep the public manifest key stable for unpacked testing. Confirm the dashboard package version before uploading. A filename change alone does not increment the manifest version.

- **Package** — Upload the extension ZIP. The portable EXE ships separately through GitHub Releases.
- **Store listing** — The maintainer reported updating the description, screenshots and promo tiles. The repository keeps the [440 × 280 small tile](store-assets/small-promo.png) and [1400 × 560 marquee](store-assets/marquee-promo.png). Both are RGB PNGs. Listing screenshots were removed from the repository and dist. For replacements, use a sample page without private data and check the image at 1280 × 800 and 640 × 400. The gallery demo used the actual reader with simulated connection status.
- **Privacy practices** — Review the single purpose, site permissions, scripting, native messaging, website content and browsing history disclosures and certifications against the uploaded package. The policy URL alone does not update dashboard answers. The extension bundles its executable scripts. The client supplies structured query arguments.
- **Review** — The host permission warning can indicate additional review time. Verify reviewer access to a compatible desktop build and check the dashboard for submission and publication status. A tag or push to master does not submit the extension.

## Chrome Web Store listing draft

This companion extension for the Windows Skydive MCP server gives your AI agent read-only access to the focused browser tab. Your agent can use the dom tool to read page structure, text, links and image URLs.

The desktop app is required. While the server is running, your connected agent can request page content on sites you allow without a click for each tab. Switching tabs changes which page the agent can read. Open the extension popup to see the connection status, current domain and last successful read.

Compatible desktop builds keep hostnames and counts for successful reads in local activity logs. You can clear logs or change retention in Skydive Settings. You can restrict site access in your browser settings or disable the extension to stop DOM reads. Your MCP client may run remotely and send results to a model provider.

## Single purpose

Read the focused page on permitted websites for the user's connected Windows Skydive MCP client.

## Permission explanations

- **HTTP and HTTPS site access** lets the extension follow the active tab on permitted websites without a click for each page. It checks the tab URL to show the domain and reads content only on a client request.
- **scripting** runs the bundled reader in the focused page to extract text, links, image URLs and selected HTML attributes.
- **nativeMessaging** connects to Windows Skydive for connection status, read requests and results.

## Reviewer test steps

Use the matching 0.2-compatible desktop build. Launch the Windows Skydive desktop app to register the native host. Start the server, focus a regular page and check the popup for Connected. Close the popup, request dom from a configured MCP client and reopen the popup to check Last read. Stop the server and verify Offline.

## Privacy disclosure for review

Windows Skydive reads the focused tab's page content when requested by a connected MCP client. This may include personal information, page text, links, image URLs, labels and HTML attributes. The extension passes results to the local Windows Skydive process, which forwards them to the authenticated client. Your client may run remotely and may forward results to a model provider according to its own configuration.

The worker keeps the latest domain, request category, time and result count in memory. The extension does not store page contents or send them to an analytics service. The extension sends the hostname and returned row count to the local desktop app on successful reads. Compatible versions record those fields, total matches, action, time, duration and status in local plaintext activity logs. Browser logs omit full URLs, selectors and page contents. Retention defaults to 30 days and users can clear the logs. The connected client may retain results. Disabling the extension stops new DOM reads and cannot recall data already delivered.

Use the [published privacy policy](https://github.com/DollarAkshay/Windows-Skydive/blob/master/extension/PRIVACY.md) in the dashboard. Review the full product's data practices and complete the dashboard disclosures.
