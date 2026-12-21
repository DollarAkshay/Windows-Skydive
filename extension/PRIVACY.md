# Windows Skydive extension privacy policy

Version 0.2.1 · December 21, 2026

The Windows Skydive Chrome extension lets an assistant connected to your Windows Skydive MCP server read the focused tab on websites you allow.

## What the extension reads

Version 0.2.1 stays connected when you switch windows. An unfocused browser can receive the query arguments but rejects the request before reading page content. When the server is running, your authenticated client can read the active, visible HTTP or HTTPS page on permitted sites without an extra click. Switching tabs changes which page is accessible. The extension checks the tab URL and focus, excludes incognito, and displays the active domain in the popup. Opening the popup does not request page content.

Requests can return page structure, text, links, image and media URLs, and HTML attributes. Results can include information outside the visible area, personal messages, account details or private links. Allow access only to sites whose contents you are comfortable sending to your client and its model provider.

## Where the data goes

The extension sends requested results through Chrome Native Messaging to the Windows Skydive application on your computer. The application passes them to the authenticated MCP client you connect. That client can run on another computer and may send results to an AI provider. Check your client's settings and the provider's privacy and retention policies before sharing. For remote connections, use an encrypted network such as Tailscale because the Skydive server uses HTTP.

The extension does not send page contents to the developer or analytics services. It does not sell data, use it for advertising or use it to determine creditworthiness.

## Storage and controls

The worker keeps only the latest successful read summary in memory for the popup, including domain, request category, time and, where applicable, result count. It does not save page contents or browsing history. For browser reads, the Windows app records the action, time, duration and result status in local activity history. It omits the query and page contents. You can change retention or clear history in Skydive Settings.

Disable the extension to stop DOM reads or remove its access to specific sites through your browser’s extension settings. Version 0.1 instead requires a click to share one tab and stops sharing on a second click, tab switch, reload or close. It cannot recall results already sent. To delete those results, use the controls provided by your MCP client and any model provider it uses. Stop the Skydive server to end access through its other desktop tools as well.

## Limited use and contact

Windows Skydive uses and transfers information received from Google APIs in accordance with the Chrome Web Store User Data Policy, including its [Limited Use requirements](https://developer.chrome.com/docs/webstore/program-policies/limited-use).

For privacy questions, contact the maintainer through [Windows Skydive on GitHub](https://github.com/DollarAkshay/Windows-Skydive/issues). Issues are public. Do not post private page contents, credentials or personal details.
