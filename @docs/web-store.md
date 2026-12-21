# Windows Skydive

## Chrome Web Store listing draft

Windows Skydive lets your connected AI assistant read text, links and image URLs in the focused tab on websites you allow. While the server runs, reads follow the active tab automatically, without a separate sharing click. Open the toolbar popup to check the connection, current domain and last successful read.

Requires Windows Skydive and its native host. Restrict site access in browser settings, disable the extension to stop DOM reads or stop the server to end desktop access. Your MCP client may run remotely and send results to a model provider.

## Single purpose

Read the focused page on permitted websites for the user's connected Windows Skydive MCP client.

## Permission explanations

- **HTTP and HTTPS site access** lets the extension follow the active tab on permitted websites without a click for each page. It checks the tab URL to show the domain and reads content only on a client request.
- **scripting** runs the bundled reader in the focused page to extract text, links, image URLs and selected HTML attributes.
- **nativeMessaging** connects to Windows Skydive for connection status, read requests and results.

## Reviewer test steps

Use the matching 0.2-compatible desktop build. In Settings select Set up extension. Start the server, focus a regular page and check the popup for Connected. Close the popup, request dom from a configured MCP client and reopen the popup to check Last read. Stop the server and verify Offline.

## Privacy disclosure for review

Windows Skydive reads the focused tab's page content when requested by a connected MCP client. This may include personal information, page text, links, image URLs, labels and HTML attributes. The extension passes results to the local Windows Skydive process, which forwards them to the authenticated client. Your client may run remotely and may forward results to a model provider according to its own configuration.

The worker keeps the latest domain, request category, time and result count in memory. The extension does not store page contents or send them to an analytics service. Windows Skydive records the action name, duration and status in local activity history without the DOM query or page response. The connected client may retain results. Disabling the extension stops new DOM reads and cannot recall data already delivered.

Use the [published privacy policy](https://github.com/DollarAkshay/Windows-Skydive/blob/master/extension/PRIVACY.md) in the dashboard. Review the full product's data practices and complete the dashboard disclosures.
