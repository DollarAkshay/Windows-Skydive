importScripts('read.js');

let port;
let status = 'connecting';
let last = null;

function setStatus(next) {
  status = next;
  const badge = {connected:'ON', connecting:'…'};
  chrome.action.setBadgeText({text: badge[next] ?? 'OFF'});
  chrome.action.setBadgeBackgroundColor({color: next === 'connected' ? '#14734e' : '#854d18'});
}

async function activeTab(win) {
  if (win.incognito) return;
  const [tab] = await chrome.tabs.query({windowId: win.id, active: true});
  if (!tab || tab.incognito || !/^https?:/.test(tab.url)) return;
  const url = new URL(tab.url);
  if (url.hostname === 'chromewebstore.google.com' ||
      (url.hostname === 'microsoftedge.microsoft.com' && url.pathname.startsWith('/addons'))) return;
  return {id: tab.id, domain: url.hostname, origin: url.origin};
}

function summary({selector, properties}, count) {
  if (properties?.includes('href')) return count === 1 ? '1 link' : count + ' links';
  if (properties?.some(p => p === 'currentSrc' || p === 'src')) {
    const kind = /\bimg\b/i.test(selector) ? 'image URL' : 'source URL';
    return count + ' ' + kind + (count === 1 ? '' : 's');
  }
  if (properties?.includes('innerText')) return 'Page text';
  if (!selector && !properties) return 'Page snapshot';
  return count === 1 ? '1 element' : count + ' elements';
}

async function read(request, source) {
  try {
    const win = await chrome.windows.getLastFocused();
    if (port !== source) return;
    if (!win.focused || win.incognito) {
      source.postMessage({error:true, text:'unfocused'});
      return;
    }
    const tab = await activeTab(win);
    if (port !== source) return;
    if (!tab) {
      source.postMessage({error:true, text:'Focus an HTTP or HTTPS tab where Skydive has site access.'});
      return;
    }
    const [reply] = await chrome.scripting.executeScript({
      target:{tabId:tab.id}, func:readPage, args:[request,tab.origin]
    });
    if (port !== source) return;
    const {text, error, count} = reply.result;
    if (error) return source.postMessage({text, error:true});
    last = {domain:tab.domain, action:summary(request,count), at:Date.now()};
    source.postMessage({text, error:false, domain:tab.domain, count});
  } catch {
    if (port === source) source.postMessage({error:true,text:'Cannot read this page. Check the extension’s site access.'});
  }
}

function connect() {
  if (port) return;
  setStatus('connecting');
  const source = chrome.runtime.connectNative('dev.dollarakshay.skydive');
  port = source;
  source.onMessage.addListener(message => {
    if (port !== source) return;
    if (message.status) setStatus(message.status);
    else if (status === 'connected') return read(message, source);
  });
  source.onDisconnect.addListener(() => {
    const reason = chrome.runtime.lastError?.message || '';
    if (port !== source) return;
    port = undefined;
    const retry = status === 'connected';
    setStatus(/not found|forbidden|not registered|failed to start/i.test(reason) ? 'setup' :
      retry ? 'offline' : 'unavailable');
    if (retry) setTimeout(connect, 500);
  });
  source.postMessage({hello:2});
}

chrome.runtime.onStartup.addListener(connect);
chrome.runtime.onInstalled.addListener(connect);
chrome.runtime.onMessage.addListener((message, sender, respond) => {
  if (message !== 'status' && message !== 'open') return;
  if (!port && message === 'open') connect();
  chrome.windows.getLastFocused().then(async win => {
    const tab = await activeTab(win);
    respond({status, domain:tab?.domain, focused:win.focused && !win.incognito, last});
  }).catch(() => respond({status, last}));
  return true;
});
connect();
