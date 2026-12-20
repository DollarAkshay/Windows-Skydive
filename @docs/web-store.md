# Windows Skydive

## Chrome Web Store listing draft

Share a single Chrome tab with your Windows Skydive MCP client. Click the toolbar icon and your connected assistant can read the page structure, extract links and image URLs, or collect visible text. For example, it can list the images in a gallery without cropping screenshots.

Requires Windows Skydive running on Windows and its native host configured in Settings. The ON badge indicates sharing. Click again, switch tabs, reload or close the tab to stop. Share only pages you want your connected assistant to read.

## Single purpose

Read the page content of a tab the user shares with their Windows Skydive MCP client.

## Permission explanations

- **activeTab** grants temporary access when the user clicks the toolbar button.
- **scripting** runs the packaged reader inside the selected document. It takes CSS selectors and field names as data. It does not execute scripts supplied by the MCP client.
- **nativeMessaging** connects the extension to Windows Skydive to receive read requests and return results. The extension includes all executable JavaScript in the package.

## Reviewer test steps

Provide a Windows build configured with the listing ID, the setup guide, and an authorized MCP test client. Start Skydive, select Set up extension in Chromium browser extension, open a regular test page and click the extension. Call dom with an empty object, then with a CSS selector. Verify the result. Click again and confirm that a new read fails until sharing resumes.

## Privacy disclosure for review

Windows Skydive reads the shared tab's page content when requested by a connected MCP client. This may include personal information, page text, links, image URLs, labels and HTML attributes. The extension passes results to the local Windows Skydive process, which forwards them to the authenticated client. Your client may run remotely and may forward results to a model provider according to its own configuration.

The extension does not store page contents or send them to an analytics service. Windows Skydive records the action name, duration and status in local activity history without the DOM query or page response. The connected client may retain results. Ending sharing stops new reads and cannot recall data already delivered.

Use the [published privacy policy](https://github.com/DollarAkshay/Windows-Skydive/blob/master/extension/PRIVACY.md) in the dashboard. Review the full product's data practices and complete the dashboard disclosures.
