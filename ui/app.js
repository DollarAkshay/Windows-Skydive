const $ = id => document.getElementById(id);
const { invoke } = window.__TAURI__.core;
let screen = 'home', category = 'All', page = 0;
let serverState, busy = false, dirty = false, revision = -1, request = 0;
let searchTimer, copyTimer, lastDay;

function notice(message = '') {
  $('notice').textContent = String(message);
  $('notice').hidden = !message;
}

function date(daysAgo = 0) {
  const d = new Date();
  d.setDate(d.getDate() - daysAgo);
  return [d.getFullYear(), d.getMonth()+1, d.getDate()].map(n => String(n).padStart(2,'0')).join('-');
}

function range() {
  switch ($('range').value) {
    case 'Yesterday': return [date(1), date(1)];
    case 'Last 7 days': return [date(6), date()];
    case 'Custom range': return [$('from').value, $('to').value];
    default: return [date(), date()];
  }
}

function row(event) {
  const div = document.createElement('div');
  div.className = 'entry';
  const result = event.result === 'OK' ? '✓ OK' : event.result;
  const cells = [
    ['time', event.time], ['tag '+event.kind.toLowerCase(), event.kind],
    ['summary', event.summary], [event.result === 'OK' ? 'ok' : event.result, result]
  ];
  for (const [cls, text] of cells) {
    const span = document.createElement('span');
    span.className = cls;
    span.textContent = text;
    div.append(span);
  }
  if (event.date !== date()) {
    const day = document.createElement('small');
    day.textContent = event.date;
    div.firstChild.append(day);
  }
  div.title = event.date + ' ' + event.time + (event.ms == null ? '' : ' · ' + event.ms + ' ms');
  return div;
}

async function load() {
  const id = ++request;
  if (screen === 'settings') return;
  const recent = screen === 'home';
  const target = $(recent ? 'recent' : 'entries');
  const [from,to] = recent ? ['',''] : range();
  const filter = {recent, from, to, page: recent ? 0 : page,
    kind: recent ? 'All' : category, search: recent ? '' : $('search').value.trim()};
  try {
    if (!recent && (!from || !to || from > to)) throw 'Choose a valid date range.';
    const rows = await invoke('history', {filter});
    if (id !== request) return;
    target.replaceChildren(...rows.slice(0,100).map(e => row(e)));
    if (!recent) {
      $('prev').disabled = !page;
      $('next').disabled = rows.length <= 100;
      $('page').textContent = 'Page ' + (page + 1);
    }
    if (!rows.length) {
      const empty = document.createElement('div');
      empty.className = 'empty';
      empty.textContent = recent ? 'No activity yet.' : 'No matching activity.';
      target.append(empty);
    }
  } catch (error) {
    if (id !== request) return;
    const empty = document.createElement('div');
    empty.className = 'empty';
    empty.textContent = String(error);
    target.replaceChildren(empty);
    $('next').disabled = true;
    $('prev').disabled = !page;
  }
}

function reset() {
  page = 0;
  $('entries').scrollTop = 0;
  load();
}

function selectedNetwork() {
  return $('network').value === 'custom' ? 'custom:' + $('customAddress').value.trim() : $('network').value;
}

async function loadAdapters() {
  const select = $('network');
  try {
    const adapters = await invoke('adapters');
    const saved = dirty ? selectedNetwork() : serverState?.settings.network ?? 'local';
    select.replaceChildren(new Option('This PC only · 127.0.0.1', 'local'));
    for (const adapter of adapters) {
      select.add(new Option(adapter.name + ' · ' + adapter.ip, adapter.id));
    }
    select.add(new Option('Custom...', 'custom'));
    select.dataset.tailscale = adapters.find(a => a.tailscale)?.id ?? '';
    selectNetwork(saved);
  } catch (error) {
    notice(error);
  }
}

function selectNetwork(saved) {
  const select = $('network');
  if (saved.startsWith('custom:')) {
    $('customAddress').value = saved.slice(7);
    saved = 'custom';
  }
  const id = saved === 'tailscale' ? select.dataset.tailscale || saved : saved;
  if (select.value !== id) {
    select.value = id;
    if (!select.value) {
      const label = saved === 'tailscale' ? 'Tailscale' : 'Saved adapter';
      select.add(new Option(label + ' (offline)', saved, false, true));
    }
  }
  $('customRow').hidden = id !== 'custom';
}

function navigate(name) {
  hideToken();
  screen = name;
  if (name === 'settings') loadAdapters();
  for (const b of document.querySelectorAll('.nav')) {
    const current = b.dataset.page === name;
    b.classList.toggle('active',current);
    $(b.dataset.page).hidden = !current;
  }
  document.querySelector('main').scrollTop = 0;
  notice();
  reset();
}

for (const b of document.querySelectorAll('.nav')) b.onclick = () => navigate(b.dataset.page);
$('viewAll').onclick = () => {
  $('range').value = 'Custom range';
  $('dates').hidden = false;
  $('from').value = date((serverState?.settings.retention ?? 30)-1);
  $('to').value = date();
  $('search').value = '';
  category = 'All';
  navigate('logs');
  highlight();
};
function highlight() {
  for (const b of $('filters').children) b.classList.toggle('active',b.textContent === category);
}
for (const kind of ['All','Capture','Input','AX','System']) {
  const b = document.createElement('button');
  b.className = 'filter';
  b.textContent = kind;
  b.onclick = () => { category = kind; highlight(); reset(); };
  $('filters').append(b);
}
highlight();
$('from').value = $('to').value = date();
$('range').onchange = () => { $('dates').hidden = $('range').value !== 'Custom range'; reset(); };
$('from').onchange = $('to').onchange = reset;
$('search').oninput = () => { clearTimeout(searchTimer); searchTimer = setTimeout(reset,200); };
$('prev').onclick = () => { page--; $('entries').scrollTop = 0; load(); };
$('next').onclick = () => { page++; $('entries').scrollTop = 0; load(); };

function render(s) {
  const running = s.phase === 'Running';
  const active = running || s.phase === 'Starting' || s.phase === 'Stopping';
  $('version').textContent = 'v' + s.version;
  $('status').className = 'status ' + s.phase;
  $('status').textContent = '● ' + s.phase;
  $('serverTitle').textContent = {
    Running:'Server is online', Stopped:'Server is offline', Starting:'Starting server…',
    Stopping:'Stopping server…', Error:'Server error'
  }[s.phase];
  $('serverDesc').textContent = s.error || (running ? 'Ready for remote connections.' :
    active ? 'Please wait.' : 'Remote access is disabled.');
  $('power').classList.toggle('start',!active);
  $('power').textContent = active ? '■  Stop server' : '▶  Start server';
  $('power').disabled = s.phase === 'Stopping';
  const t = s.seconds;
  $('uptime').textContent = t == null ? '—' : [Math.floor(t/3600),Math.floor(t/60)%60,t%60]
    .map(n => String(n).padStart(2,'0')).join(':');
  $('endpoint').textContent = running ? s.endpoint : 'Unavailable while stopped';
  $('copy').disabled = $('copyToken').disabled = $('reveal').disabled = !running;
  if (!running) hideToken();
  $('warning').hidden = !s.logError;
  $('customAddress').disabled = $('network').disabled = $('port').disabled = active;
  $('portNote').textContent = active ? 'Stop the server to change the network or port.' : 'Changes save automatically.';
  if (serverState?.settings.toast_size !== s.settings.toast_size) {
    document.body.style.setProperty('--ui-scale', s.settings.toast_size / 100);
  }
  if (!dirty) {
    selectNetwork(s.settings.network);
    $('port').value = s.settings.port;
    $('retention').value = s.settings.retention;
    $('uiScale').value = s.settings.toast_size;
    $('toastMs').value = s.settings.toast_ms;
    $('toastCorner').value = s.settings.toast_corner ?? 'bottom_left';
  }

  serverState = s;
  if (revision !== s.revision || lastDay !== date()) {
    lastDay = date();
    revision = s.revision;
    if (screen === 'home' || (!page && !$('entries').scrollTop)) load();
  }
}

async function control(action,settings = null, edit = 0) {
  if (busy && action === 'status') return;
  const id = ++controlId;
  busy = true;
  if (action !== 'status') { notice(); $('power').disabled = true; }
  try {
    const s = await invoke('control',{action,settings});
    if (id !== controlId) return;
    if (action === 'save' && edit === editId) {
      dirty = false;
      showToast('Settings saved');
    }
    render(s);
  } catch (error) {
    if (id === controlId) {
      notice(error);
      $('power').disabled = serverState?.phase === 'Stopping';
    }
  } finally {
    if (id === controlId) busy = false;
  }
}
let controlId = 0;
let toastTimer, editId = 0, pendingSave = Promise.resolve();
function showToast(message) {
  clearTimeout(toastTimer);
  $('saved').textContent = message;
  $('saved').hidden = false;
  toastTimer = setTimeout(() => $('saved').hidden = true, 1800);
}

$('power').onclick = async () => {
  const stop = ['Running','Starting'].includes(serverState.phase);
  await pendingSave;
  if (!stop && dirty) {
    navigate('settings');
    saveSettings();
    return;
  }
  control(stop ? 'stop' : 'start');
};

function saveSettings() {
  if (!dirty) return;
  if (!$('port').checkValidity() || !$('retention').checkValidity()) {
    notice('Enter a port from 1 to 65535 and a retention period from 1 to 3650 days.');
    return;
  }
  const network = $('network').disabled ? serverState.settings.network : selectedNetwork();
  const settings = {network,port:Number($('port').value),
    retention:Number($('retention').value),...toastSettings()};
  if (settings.network === 'custom:') {
    notice('Enter an IPv4 address or hostname.');
    return;
  }
  const edit = editId;
  pendingSave = pendingSave.then(() => control('save', settings, edit));
}

for (const id of ['network','customAddress','port','retention','toastCorner','uiScale','toastMs']) {
  const field = $(id);
  field.oninput = () => {
    dirty = true;
    editId++;
    notice();
    $('saved').hidden = true;
    $('customRow').hidden = $('network').value !== 'custom';
  };
  field.onchange = () => {
    if (id === 'network' && selectedNetwork() === 'custom:') {
      $('customAddress').focus();
      return;
    }
    saveSettings();
  };
  field.onkeydown = event => {
    if (event.key === 'Enter' && field.tagName === 'INPUT') field.blur();
  };
}
$('copy').onclick = async () => {
  try { await navigator.clipboard.writeText(serverState.endpoint); $('copy').textContent = 'Copied'; }
  catch { $('copy').textContent = 'Unavailable'; }
  clearTimeout(copyTimer);
  copyTimer = setTimeout(() => $('copy').textContent = 'Copy',2000);
};
function toastSettings() {
  return {toast_corner: $('toastCorner').value, toast_size: Number($('uiScale').value),
    toast_ms: Number($('toastMs').value)};
}

for (const id of ['single','burst']) {
  $(id).onclick = async () => {
    $('single').disabled = $('burst').disabled = true;
    try { await invoke('preview_toast', {settings: toastSettings(), burst: id === 'burst'}); }
    catch (error) { notice(error); }
    finally { $('single').disabled = $('burst').disabled = false; }
  };
}

// Discard late replies if the user switches pages or leaves the window.
let tokenTimer, tokenCopyTimer, tokenRequest = 0;
function hideToken() {
  tokenRequest++;
  clearTimeout(tokenTimer);
  $('secret').textContent = '••••••••••••••••';
  $('reveal').textContent = 'Reveal';
}
window.addEventListener('blur', hideToken);
document.addEventListener('visibilitychange', hideToken);
$('reveal').onclick = async () => {
  if ($('reveal').textContent === 'Hide') return hideToken();
  const request = ++tokenRequest;
  try {
    const token = await invoke('bearer_token');
    if (request !== tokenRequest) return;
    $('secret').textContent = token;
    $('reveal').textContent = 'Hide';
    tokenTimer = setTimeout(hideToken, 10000);
  } catch (error) { notice(error); }
};
$('copyToken').onclick = async () => {
  try {
    await navigator.clipboard.writeText(await invoke('bearer_token'));
    $('copyToken').textContent = 'Copied';
  } catch { $('copyToken').textContent = 'Unavailable'; }
  clearTimeout(tokenCopyTimer);
  tokenCopyTimer = setTimeout(() => $('copyToken').textContent = 'Copy', 2000);
};
const login = $('startAtLogin');
invoke('start_at_login').then(enabled => {
  login.checked = enabled;
  login.disabled = false;
}).catch(notice);
login.onchange = async () => {
  login.disabled = true;
  try {
    login.checked = await invoke('start_at_login', {enabled: login.checked});
    showToast('Settings saved');
  } catch (error) {
    login.checked = !login.checked;
    notice(error);
  } finally {
    login.disabled = false;
  }
};

invoke('browser_setup').then(id => {
  const status = $('browserStatus');
  const button = $('installBrowser');
  $('storeUrl').textContent = 'https://chromewebstore.google.com/detail/' + id;
  button.disabled = false;
  button.onclick = async () => {
    button.disabled = true;
    status.textContent = 'Setting up browser integration…';
    try {
      status.textContent = await invoke('install_browser_extension');
      button.textContent = 'Repair setup';
    } catch (error) {
      status.textContent = String(error);
      button.textContent = 'Retry setup';
    } finally {
      $('storeFallback').hidden = false;
      button.disabled = false;
    }
  };
}).catch(notice);
$('folder').onclick = () => invoke('open_logs').catch(notice);
$('clear').onclick = () => $('confirm').hidden = false;
$('cancel').onclick = () => $('confirm').hidden = true;
$('delete').onclick = async () => {
  $('confirm').hidden = true;
  try {
    await invoke('clear_logs');
    $('recent').replaceChildren();
    $('entries').replaceChildren();
    showToast('Logs cleared');
  } catch (error) { notice(error); }
};
control('status');
setInterval(() => control('status'),900);
