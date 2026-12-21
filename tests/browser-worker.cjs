const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const test = require('node:test');
const tick = () => new Promise(resolve => setImmediate(resolve));

function event() {
  return {addListener(fn) { this.fire = fn; }};
}

async function setup() {
  const win = {id:1, focused:true};
  const tab = {id:42, url:'https://example.org/private?id=secret'};
  const requests = [], ports = [];
  const chrome = {
    action:{setBadgeText() {}, setBadgeBackgroundColor() {}},
    windows:{getLastFocused:async () => win, onFocusChanged:event()},
    tabs:{query:async ({active,windowId}) => {
      assert.equal(active,true);
      assert.equal(windowId,win.id);
      return [tab];
    }},
    scripting:{async executeScript(request) {
      requests.push(request);
      return [{result:{text:'private result', count:3}}];
    }},
    runtime:{
      onStartup:event(),onInstalled:event(),onMessage:event(),
      connectNative(name) {
        assert.equal(name,'dev.dollarakshay.skydive');
        const port = {onDisconnect:event(),onMessage:event(),sent:[],
          disconnect(){this.closed=true;}, postMessage(data){this.sent.push(data);}};
        ports.push(port);
        return port;
      }
    }
  };
  const context=vm.createContext({chrome,importScripts:load,URL,setTimeout:fn=>setImmediate(fn)});
  function load(file){vm.runInContext(fs.readFileSync('extension/'+file,'utf8'),context);}
  load('worker.js');
  await tick();
  const state=()=>new Promise(resolve=>chrome.runtime.onMessage.fire('status',{},resolve));
  const port=ports[0];
  assert.equal(port.sent[0].hello,2);
  return {win,tab,chrome,requests,port,ports,state,send:port.onMessage.fire};
}

test('offline then connected without reading until an MCP request',async()=>{
  const {state,requests,send}=await setup();
  send({status:'offline'});
  assert.equal((await state()).status,'offline');
  send({status:'connected'});
  assert.equal((await state()).status,'connected');
  assert.equal(requests.length,0);
});

test('follows the focused tab and keeps only the latest summary',async()=>{
  const {tab,state,requests,port,send}=await setup();
  send({status:'connected'});
  await send({selector:'article img',properties:['currentSrc']});
  assert.equal(requests[0].target.tabId,42);
  assert.equal(requests[0].args[1],'https://example.org');
  assert.equal(port.sent.at(-1).text,'private result');
  assert.equal(port.sent.at(-1).domain,'example.org');
  assert.equal(port.sent.at(-1).count,3);
  assert.doesNotMatch(JSON.stringify(port.sent.at(-1)),/secret|currentSrc/);
  tab.id=71;
  tab.url='https://other.example/test';
  const data=await state();
  assert.equal(data.domain,'other.example');
  assert.equal(data.last.domain,'example.org');
  assert.equal(data.last.action,'3 image URLs');
  assert.doesNotMatch(JSON.stringify(data),/private|secret|article|currentSrc/);
  await send({selector:'body',properties:['innerText']});
  assert.equal(requests[1].target.tabId,71);
  assert.equal((await state()).last.action,'Page text');
  assert.equal((await state()).last.domain,'other.example');
  await send({properties:['href','innerText']});
  assert.equal((await state()).last.action,'3 links');
  assert.equal(port.sent.at(-1).domain,'other.example');
});

test('blocks private, restricted and unfocused pages',async()=>{
  const {tab,win,send,requests,port}=await setup();
  send({status:'connected'});
  tab.incognito=true;
  await send({});
  tab.incognito=false;
  for (tab.url of ['chrome://settings','https://chromewebstore.google.com/','file:///test',undefined]) await send({});
  win.focused=false;
  tab.url='https://example.org/';
  await send({});
  assert.equal(requests.length,0);
  assert.equal(port.sent.at(-1).error,true);
  assert.equal(port.sent.at(-1).domain,undefined);
});

test('stays connected on blur and rechecks focus before reading',async()=>{
  const {win,ports,port,send,state,requests}=await setup();
  send({status:'connected'});
  win.focused=false;
  await send({selector:'main'});
  assert.equal(port.sent.at(-1).error,true);
  assert.equal(port.sent.at(-1).text,'unfocused');
  assert.equal(requests.length,0);
  assert.equal((await state()).status,'connected');
  assert.equal((await state()).domain,'example.org');
  assert.equal((await state()).focused,false);
  win.focused=true;
  assert.equal((await state()).focused,true);
  assert.equal(ports.length,1);
  port.onDisconnect.fire();
  await tick();await tick();
  assert.equal(ports.length,2);
});

test('reports missing native host and retries on popup open',async()=>{
  const {chrome,ports,port,state}=await setup();
  chrome.runtime.lastError={message:'Specified native messaging host not found.'};
  port.onDisconnect.fire();
  assert.equal((await state()).status,'setup');
  chrome.runtime.onMessage.fire('open',{},()=>{});
  await tick();
  assert.equal(ports.length,2);
});
