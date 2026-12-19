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

function navigate(name) {
  hideToken();
  screen = name;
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
  $('port').disabled = active;
  $('portNote').textContent = active ? 'Stop the server to change its port.' : 'Save changes before starting the server.';
  if (!dirty) {
    $('port').value = s.settings.port;
    $('retention').value = s.settings.retention;
    $('toastSize').value = s.settings.toast_size;
    $('toastMs').value = s.settings.toast_ms;
    $('toastCorner').value = s.settings.toast_corner ?? 'bottom_left';
  }
  $('save').disabled = !dirty;
  serverState = s;
  if (revision !== s.revision || lastDay !== date()) {
    lastDay = date();
    revision = s.revision;
    if (screen === 'home' || (!page && !$('entries').scrollTop)) load();
  }
}

async function control(action,settings = null) {
  if (busy && action === 'status') return;
  const id = ++controlId;
  busy = true;
  if (action !== 'status') { notice(); $('power').disabled = $('save').disabled = true; }
  try {
    const s = await invoke('control',{action,settings});
    if (id !== controlId) return;
    if (action === 'save') { dirty = false; $('saved').textContent = 'Settings saved'; }
    render(s);
  } catch (error) {
    if (id === controlId) notice(error);
  } finally {
    if (id === controlId) busy = false;
  }
}
let controlId = 0;
$('power').onclick = () => {
  const stop = ['Running','Starting'].includes(serverState.phase);
  if (!stop && dirty) { navigate('settings'); notice('Save your settings before starting.'); return; }
  control(stop ? 'stop' : 'start');
};
$('port').oninput = $('retention').oninput = $('toastCorner').oninput = $('toastSize').oninput = $('toastMs').oninput = () => {
  dirty = true;
  $('saved').textContent = '';
  $('save').disabled = false;
};
$('save').onclick = () => {
  if ($('port').reportValidity() && $('retention').reportValidity())
    control('save',{port:Number($('port').value),retention:Number($('retention').value),...toastSettings()});
};
$('copy').onclick = async () => {
  try { await navigator.clipboard.writeText(serverState.endpoint); $('copy').textContent = 'Copied'; }
  catch { $('copy').textContent = 'Unavailable'; }
  clearTimeout(copyTimer);
  copyTimer = setTimeout(() => $('copy').textContent = 'Copy',2000);
};
function toastSettings() {
  return {toast_corner: $('toastCorner').value, toast_size: Number($('toastSize').value),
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
$('folder').onclick = () => invoke('open_logs').catch(notice);
$('clear').onclick = () => $('confirm').hidden = false;
$('cancel').onclick = () => $('confirm').hidden = true;
$('delete').onclick = async () => {
  $('confirm').hidden = true;
  try {
    await invoke('clear_logs');
    $('recent').replaceChildren();
    $('entries').replaceChildren();
    $('saved').textContent = 'Logs cleared';
  } catch (error) { notice(error); }
};
control('status');
setInterval(() => control('status'),900);
