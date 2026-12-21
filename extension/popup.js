const states = {
  connected: ['Connected', ''],
  connecting: ['Checking', 'Checking the Skydive connection…'],
  offline: ['Offline', 'Open Windows Skydive and click Start server.'],
  busy: ['Busy', 'Server busy. Retrying…'],
  setup: ['Setup required', 'Open Windows Skydive, then reopen this popup.'],
  unavailable: ['Unavailable', 'Restart the latest Windows Skydive app, then reopen this popup.']
};

function render({status, domain, focused, last}) {
  const [label, message] = states[status];
  const badge = document.getElementById('status');
  badge.textContent = label;
  badge.className = status;
  const detail = document.getElementById('message');
  detail.hidden = !message;
  detail.textContent = message;
  const focus = document.getElementById('focus');
  focus.textContent = !domain ? 'Restricted' : focused ? 'Focused' : 'Unfocused';
  focus.className = domain && focused ? 'focused' : '';
  const site = document.getElementById('domain');
  site.textContent = site.title = domain || 'Active tab';
  const line = document.getElementById('last');
  line.textContent = line.title = last ? last.domain + ' · ' + last.action : 'No requests yet';
  const seconds = last ? Math.max(0, Math.floor((Date.now() - last.at) / 1000)) : 0;
  document.getElementById('age').textContent = !last ? '' :
    seconds < 60 ? seconds + 's ago' :
    seconds < 3600 ? Math.floor(seconds / 60) + 'm ago' : Math.floor(seconds / 3600) + 'h ago';
}

async function refresh(message = 'status') {
  try {
    render(await chrome.runtime.sendMessage(message));
  } catch {
    render({status:'unavailable'});
  }
  setTimeout(refresh, 1000);
}
refresh('open');
