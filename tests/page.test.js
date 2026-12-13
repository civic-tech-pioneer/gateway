// The gateway page (`ui/app.js`, TECHNICAL 4) against a scripted `watane` and a small DOM.
// Run: `node tests/page.test.js`. No browser, no dependency.
'use strict';
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const SOURCE = fs.readFileSync(path.join(__dirname, '..', 'ui', 'app.js'), 'utf8');
const GENERIC = 'That did not work. Try again; if it goes on, restart watane.';
const LEAK = 'host said secret-9d41';

class El {
  constructor(tag) {
    this.tag = tag; this.children = []; this.listeners = {}; this.dataset = {};
    this.className = ''; this.hidden = false; this.value = ''; this.text = '';
  }
  get textContent() { return this.text + this.children.map((c) => c.textContent).join(' '); }
  set textContent(text) { this.text = String(text); this.children = []; }
  appendChild(child) { this.children.push(child); return child; }
  replaceChildren() { this.children = []; }
  addEventListener(type, fn) { (this.listeners[type] = this.listeners[type] || []).push(fn); }
  fire(type) { for (const fn of this.listeners[type] || []) fn({ preventDefault() {} }); }
  focus() {}
}

// A page over `replies`: fn -> the reply (or a function of the args) that watane.call resolves to.
function load(replies) {
  const ids = {};
  for (const id of ['add', 'host', 'header', 'value', 'error', 'no-routes']) ids[id] = new El(id);
  const body = new El('tbody');
  const calls = [];
  const logged = [];
  const sink = (...args) => logged.push(args.map(String).join(' '));
  const listeners = [];
  const watane = {
    call(fn, args) {
      calls.push({ fn, args });
      const reply = replies[fn];
      return new Promise((resolve) => resolve(typeof reply === 'function' ? reply(args) : reply));
    },
    on(fn) { listeners.push(fn); },
  };
  const document = {
    getElementById: (id) => ids[id],
    querySelector: () => body,
    createElement: (tag) => new El(tag),
  };
  vm.runInNewContext(SOURCE, {
    document, watane, console: { log: sink, error: sink, warn: sink, info: sink, debug: sink },
  });
  const rows = () => body.children.map((r) => r.children.map((c) => c.textContent));
  const text = () => [ids.error.textContent, body.textContent].join('\n');
  const button = (i, label) => body.children[i].children[3].children.find((b) => b.textContent === label);
  return { ids, body, calls, logged, listeners, rows, text, button };
}

const same = (actual, expected, msg) => assert.strictEqual(JSON.stringify(actual), JSON.stringify(expected), msg);
const settle = () => new Promise((resolve) => setImmediate(resolve));
const ROUTES = [
  { host: 'api.example.com', header: 'authorization', value: 'Bearer {jev.key}' },
  { host: 'b.example.org', header: 'x-api-key', value: '${b.key}' },
];
const fill = (page, host, header, value) => {
  page.ids.host.value = host; page.ids.header.value = header; page.ids.value.value = value;
};
const fields = (page) => [page.ids.host.value, page.ids.header.value, page.ids.value.value];

async function ac1_drawsTableFromList() {
  const page = load({ 'routes.list': { ok: ROUTES } });
  await settle();
  // F-PAGE-1: host, header, template, Replace and Remove per row.
  assert.deepStrictEqual(page.rows().map((r) => r.slice(0, 3)), ROUTES.map((r) => [r.host, r.header, r.value]));
  for (let i = 0; i < 2; i++) {
    assert.ok(page.button(i, 'Replace') && page.button(i, 'Remove'));
  }
  assert.strictEqual(page.ids['no-routes'].hidden, true);
  assert.deepStrictEqual(page.calls.map((c) => c.fn), ['routes.list']);
}

async function ac1_emptyListSaysNoRoutes() {
  const page = load({ 'routes.list': { ok: [] } });
  await settle();
  // F-PAGE-1: an empty list says there are no routes.
  assert.strictEqual(page.ids['no-routes'].hidden, false);
  assert.strictEqual(page.rows().length, 0);
}

async function ac2_putSuccessClearsAndRereads() {
  const page = load({ 'routes.list': { ok: [] }, 'routes.put': { ok: null } });
  await settle();
  fill(page, ' a.example.com ', 'authorization', 'Bearer ${a.key}');
  const before = page.calls.length;
  page.ids.add.fire('submit');
  await settle();
  // F-PAGE-2: put with {route}, fields cleared, list re-read.
  same(page.calls.slice(before), [
    { fn: 'routes.put', args: { route: { host: 'a.example.com', header: 'authorization', value: 'Bearer ${a.key}' } } },
    { fn: 'routes.list', args: null },
  ]);
  assert.deepStrictEqual(fields(page), ['', '', '']);
  assert.strictEqual(page.ids.error.textContent, '');
}

async function ac2_eachKnownCaseHasOwnTextAndKeepsFields() {
  const seen = new Set();
  for (const err of ['bad-host', 'bad-header', 'bad-value', 'not-page']) {
    const page = load({ 'routes.list': { ok: [] }, 'routes.put': { err } });
    await settle();
    fill(page, 'h', 'x', 'v');
    page.ids.add.fire('submit');
    await settle();
    // F-PAGE-2: a fixed text per case, fields kept.
    const shown = page.ids.error.textContent;
    assert.ok(shown && shown !== GENERIC, err);
    assert.ok(!seen.has(shown), 'distinct text for ' + err);
    seen.add(shown);
    assert.deepStrictEqual(fields(page), ['h', 'x', 'v'], err);
  }
}

async function ac3_unknownCaseRejectedAndThrownShowGeneric() {
  const variants = [
    () => ({ err: LEAK }),
    () => ({ err: 'constructor' }),
    () => ({ err: '__proto__' }),
    () => Promise.reject(new Error(LEAK)),
    () => { throw new Error(LEAK); },
  ];
  for (const reply of variants) {
    const page = load({ 'routes.list': { ok: [] }, 'routes.put': reply });
    await settle();
    fill(page, 'h', 'x', 'v');
    page.ids.add.fire('submit');
    await settle();
    // F-PAGE-3: one generic text, never the error's words; fields kept.
    assert.strictEqual(page.ids.error.textContent, GENERIC);
    assert.ok(!page.text().includes(LEAK) && !page.logged.join('\n').includes(LEAK));
    assert.deepStrictEqual(fields(page), ['h', 'x', 'v']);
  }
  // F-PAGE-3: a failed list read and a failed remove show the generic text too.
  let page = load({ 'routes.list': () => { throw new Error(LEAK); } });
  await settle();
  assert.strictEqual(page.ids.error.textContent, GENERIC);
  page = load({ 'routes.list': { ok: ROUTES }, 'routes.remove': { err: LEAK } });
  await settle();
  page.button(0, 'Remove').fire('click');
  await settle();
  assert.strictEqual(page.ids.error.textContent, GENERIC);
  assert.ok(!page.text().includes(LEAK));
}

async function ac4_replaceFillsForm() {
  const page = load({ 'routes.list': { ok: ROUTES } });
  await settle();
  page.button(1, 'Replace').fire('click');
  // F-ROUTE-3: Replace fills the form from the row.
  assert.deepStrictEqual(fields(page), ['b.example.org', 'x-api-key', '${b.key}']);
}

async function ac4_removeCallsAndRereads() {
  const page = load({ 'routes.list': { ok: ROUTES }, 'routes.remove': { ok: true } });
  await settle();
  const before = page.calls.length;
  page.button(0, 'Remove').fire('click');
  await settle();
  // F-ROUTE-3: remove with {host}, then re-read.
  same(page.calls.slice(before), [
    { fn: 'routes.remove', args: { host: 'api.example.com' } },
    { fn: 'routes.list', args: null },
  ]);
}

async function ac4_changedMessageRereads() {
  const page = load({ 'routes.list': { ok: ROUTES } });
  await settle();
  const before = page.calls.length;
  page.listeners.forEach((fn) => fn({ type: 'other' }));
  await settle();
  assert.strictEqual(page.calls.length, before);
  page.listeners.forEach((fn) => fn({ type: 'changed' }));
  await settle();
  // F-ROUTE-3: a changed message re-reads the list.
  assert.deepStrictEqual(page.calls.slice(before).map((c) => c.fn), ['routes.list']);
}

// F-ROUTE-1 (review S490 F1.1): the page's examples are templates the gateway reads, `{<key>}`;
// a `$` before the brace would be literal text and reach the host in front of the value.
async function f_route_1_pageExamplesAreTemplates() {
  const html = fs.readFileSync(path.join(__dirname, '..', 'ui', 'index.html'), 'utf8');
  assert.ok(html.includes('<code>Bearer {jev.key}</code>'), 'hint example');
  assert.ok(html.includes('placeholder="Bearer {jev.key}"'), 'placeholder example');
  assert.ok(!html.includes('${'), 'no ${ in the page');
}

(async () => {
  for (const test of [ac1_drawsTableFromList, ac1_emptyListSaysNoRoutes, ac2_putSuccessClearsAndRereads,
    ac2_eachKnownCaseHasOwnTextAndKeepsFields, ac3_unknownCaseRejectedAndThrownShowGeneric,
    ac4_replaceFillsForm, ac4_removeCallsAndRereads, ac4_changedMessageRereads,
    f_route_1_pageExamplesAreTemplates]) {
    await test();
  }
  console.log('page: table, form, remove, changed re-read, only known error texts, template examples: passed');
})().catch((error) => { console.error(error); process.exit(1); });
