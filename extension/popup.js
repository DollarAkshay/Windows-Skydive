const states = {
  connected: ['Connected', 'Active tab'],
  restricted: ['Restricted', 'Open a regular web page where Skydive has site access.'],
  idle: ['Waiting', 'Focus this browser to connect.'],
  connecting: ['Checking', 'Checking the Skydive connection…'],
  offline: ['Offline', 'Open Windows Skydive and click Start server.'],
  busy: ['Busy', 'Another browser is connected. Retrying…'],
  setup: ['Setup required', 'Open Skydive Settings and click Set up extension.'],
  unavailable: ['Unavailable', 'Check that you have the latest Skydive EXE and run Set up extension again.']
};

function render({status, domain, last}) {
  const state = status === 'connected' && !domain ? 'restricted' : status;
  const [label, message] = states[state];
  const badge = document.getElementById('status');
  badge.textContent = label;
  badge.className = state;
  document.getElementById('message').textContent = message;
  const site = document.getElementById('domain');
  site.textContent = site.title = state === 'connected' ? domain : '';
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
