importScripts('read.js');

let shared;
function stop() {
  const previous = shared;
  shared = undefined;
  previous?.port.disconnect();
  chrome.action.setBadgeText({text: ''});
  chrome.action.setTitle({title: 'Share this tab with Windows Skydive'});
}

chrome.action.onClicked.addListener(async tab => {
  const toggleOff = shared?.id === tab.id;
  stop();
  if (toggleOff) return;
  try {
    if (!/^https?:/.test(tab.url) || tab.incognito) throw Error();
    const target = {tabId: tab.id};
    const [page] = await chrome.scripting.executeScript({target, func: () => document.visibilityState});
    if (page.result !== 'visible' || !page.documentId) throw Error();
    const port = chrome.runtime.connectNative('dev.dollarakshay.skydive');
    shared = {id: tab.id, port};
    chrome.action.setBadgeText({text: 'ON'});
    chrome.action.setTitle({title: 'Stop sharing with Windows Skydive'});
    port.onDisconnect.addListener(() => {
      void chrome.runtime.lastError;
      if (shared?.port !== port) return;
      stop();
      chrome.action.setBadgeText({text: 'OFF'});
      chrome.action.setTitle({title: 'Disconnected. Check native host setup and start Skydive, then click to retry.'});
    });
    port.onMessage.addListener(async args => {
      try {
        const [reply] = await chrome.scripting.executeScript({
          target: {tabId: tab.id, documentIds: [page.documentId]},
          func: readPage, args: [args]
        });
        if (shared?.port === port) port.postMessage(reply.result);
      } catch {
        if (shared?.port === port) stop();
      }
    });
  } catch {
    chrome.action.setBadgeText({text: 'OFF'});
    chrome.action.setTitle({title: 'Open a regular HTTP or HTTPS tab and try again.'});
  }
});

chrome.tabs.onRemoved.addListener(id => { if (shared?.id === id) stop(); });
chrome.tabs.onActivated.addListener(tab => { if (shared && shared.id !== tab.tabId) stop(); });
chrome.tabs.onUpdated.addListener((id, change) => {
  if (shared?.id === id && change.status === 'loading') stop();
});
