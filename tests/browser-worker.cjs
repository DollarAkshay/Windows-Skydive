const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const test = require('node:test');

function event() {
  return {addListener(fn) { this.fire = fn; }};
}

function setup() {
  let badge, port, target;
  const tab = {id: 42, url: 'https://example.org/'};
  const chrome = {
    action: {
      onClicked: event(),
      setBadgeText({text}) { badge = text; },
      setTitle() {}
    },
    tabs: {onRemoved: event(), onActivated: event(), onUpdated: event()},
    scripting: {
      async executeScript(request) {
        target = request.target;
        if (!request.args) return [{result:'visible',documentId:'original'}];
        return [{result:{text:'sample'}}];
      }
    },
    runtime: {
      connectNative(name) {
        assert.equal(name, 'dev.dollarakshay.skydive');
        port = {
          onDisconnect: event(), onMessage: event(),
          disconnect() { this.closed = true; },
          postMessage(reply) { this.reply = reply; }
        };
        return port;
      }
    }
  };
  const scope = vm.createContext({chrome, importScripts: load});
  function load(file) {
    vm.runInContext(fs.readFileSync('extension/' + file,'utf8'),scope);
  }
  load('worker.js');
  return {chrome, tab, click: chrome.action.onClicked.fire,
    get port() { return port; }, get target() { return target; }, get badge() { return badge; }};
}

test('reads only the document shared by a click', async () => {
  const app = setup();
  assert.equal(app.port, undefined);
  await app.click(app.tab);
  assert.equal(app.badge, 'ON');
  await app.port.onMessage.fire({selector:'article img'});
  assert.equal(app.target.tabId,42);
  assert.equal(app.target.documentIds[0],'original');
  assert.equal(app.port.reply.text,'sample');
  await app.click(app.tab);
  assert.ok(app.port.closed);
  assert.equal(app.badge,'');
});

test('ignores private tabs and browser pages', async () => {
  const app = setup();
  await app.click({...app.tab, incognito:true});
  await app.click({...app.tab, url:'chrome://settings'});
  assert.equal(app.port,undefined);
});

test('stops on switch, navigation, close and native disconnect', async () => {
  const app = setup();
  const tabs = app.chrome.tabs;
  for (const end of [
    () => tabs.onActivated.fire({tabId:43}),
    () => tabs.onUpdated.fire(42,{status:'loading'}),
    () => tabs.onRemoved.fire(42),
    () => app.port.onDisconnect.fire()
  ]) {
    await app.click(app.tab);
    const pending = app.port.onMessage.fire({});
    end();
    await pending;
    assert.ok(app.port.closed);
    assert.equal(app.port.reply, undefined);
    assert.notEqual(app.badge, 'ON');
  }
});
