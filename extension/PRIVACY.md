# Windows Skydive extension privacy policy

Effective December 20, 2026

The Windows Skydive Chrome extension lets an assistant connected to your Windows Skydive MCP server read a tab you choose to share.

## What the extension reads

Click the extension icon to share the current tab. While the **ON** badge is visible, your connected client can request multiple reads without asking again. The page must be visible and focused for a read. The extension uses the tab URL to check that the page uses HTTP or HTTPS and tracks the tab and document IDs to keep reads on the chosen document.

Requests can return page structure, text, links, image and media URLs, and HTML attributes. Results can include information outside the visible area, personal messages, account details or private links. Share only pages whose contents you are comfortable sending to your client and its model provider.

## Where the data goes

The extension sends requested results through Chrome Native Messaging to the Windows Skydive application on your computer. The application passes them to the authenticated MCP client you connect. That client can run on another computer and may send results to an AI provider. Check your client's settings and the provider's privacy and retention policies before sharing. For remote connections, use an encrypted network such as Tailscale because the Skydive server uses HTTP.

The extension does not send page contents to the developer or analytics services. It does not sell data, use it for advertising or use it to determine creditworthiness.

## Storage and controls

The extension keeps sharing state in memory and does not save page contents. For browser reads, the Windows app records the action, time, duration and result status in local activity history. It omits the query and page contents. You can change retention or clear history in Skydive Settings.

Click the icon again, switch tabs, reload or close the tab to stop sharing. Stopping sharing prevents further extension reads. It cannot recall results already sent. To delete those results, use the controls provided by your MCP client and any model provider it uses. Stop the Skydive server to end access through its other desktop tools as well.

## Limited use and contact

Windows Skydive uses and transfers information received from Google APIs in accordance with the Chrome Web Store User Data Policy, including its [Limited Use requirements](https://developer.chrome.com/docs/webstore/program-policies/limited-use).

For privacy questions, contact the maintainer through [Windows Skydive on GitHub](https://github.com/DollarAkshay/Windows-Skydive/issues). Issues are public. Do not post private page contents, credentials or personal details.
