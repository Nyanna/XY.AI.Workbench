import assert from 'node:assert/strict';
import { once } from 'node:events';
import { mkdtemp, readdir, readFile, rm } from 'node:fs/promises';
import { createServer, request } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { test } from 'node:test';
import type { TestContext } from 'node:test';
import type { EvaluationOutput } from './DocumentSession.ts';
import { JavaScriptConsoleServer } from './JavaScriptConsoleServer.ts';

async function temporaryDirectory(t: TestContext): Promise<string> {
  const directory = await mkdtemp(join(tmpdir(), 'xy-console-test-'));
  t.after(() => rm(directory, { recursive: true, force: true }));
  return directory;
}

async function start(t: TestContext, directory: string, mcpUrl?: string) {
  const server = await new JavaScriptConsoleServer(directory, mcpUrl).start(0);
  const address = server.address();
  assert.ok(address && typeof address !== 'string');
  const base = `http://127.0.0.1:${address.port}`;
  const close = async () => {
    if (!server.listening) return;
    const closed = once(server, 'close');
    server.close();
    await closed;
  };
  t.after(close);
  const headers = { 'Session-Id': '../test' };
  const evaluate = async (script: string, id = headers['Session-Id']): Promise<EvaluationOutput> => {
    const response = await fetch(base + '/console', {
      method: 'POST', headers: { 'Session-Id': id, 'Content-Type': 'application/json' },
      body: JSON.stringify({ script }), signal: AbortSignal.timeout(5_000),
    });
    assert.equal(response.status, 200);
    return await response.json() as EvaluationOutput;
  };
  return { base, close, evaluate, headers, server };
}

async function startMcpc(t: TestContext) {
  const requests: { method: string; session: string; filter: unknown; control: unknown; spill: unknown; params: Record<string, unknown> }[] = [];
  const initialized = new Set(['existing-a', 'existing-b']);
  const inputSchema = {
    type: 'object', additionalProperties: false, required: ['items'],
    properties: { items: { type: 'array', minItems: 1, items: { $ref: '#/$defs/item' } } },
    $defs: { item: { type: 'object', required: ['text'], properties: { text: { type: 'string', minLength: 2 } } } },
  };
  const server = createServer(async (req, res) => {
    let body = '';
    for await (const chunk of req.setEncoding('utf8')) body += chunk;
    const { id, method, params } = JSON.parse(body) as { id?: string; method: string; params: Record<string, unknown> };
    const session = String(req.headers['x-mcpc-session-id']);
    requests.push({ method, session, filter: req.headers['x-mcpc-tools'], control: req.headers['x-mcpc-control'], spill: req.headers['x-mcpc-spill'], params });
    if (method === 'notifications/initialized') {
      initialized.add(session);
      res.writeHead(202).end();
      return;
    }
    let result: unknown;
    let error: { code: number; message: string } | undefined;
    if (method === 'initialize') result = { protocolVersion: '2025-11-25' };
    else if (!initialized.has(session)) error = { code: -32002, message: 'Session is not initialized' };
    else if (method === 'tools/list') {
      result = params['cursor'] === 'page-2'
        ? { tools: ['console', 'tool-with-dash'].map(name => ({ name, inputSchema: { type: 'object', maxProperties: 0 } })) }
        : { tools: [{ name: 'echo', description: 'Echo arguments', inputSchema }], nextCursor: 'page-2' };
    } else if (method === 'tools/call' && params['name'] === 'console') {
      error = { code: -32602, message: 'Tool not enabled for this session' };
    } else if (method === 'tools/call') {
      result = {
        content: [{ type: 'text', text: 'result' }],
        structuredContent: { session, args: params['arguments'] },
        isError: params['name'] === 'tool-with-dash',
      };
    } else error = { code: -32601, message: 'Unknown method' };
    res.writeHead(200, { 'Content-Type': 'application/json' }).end(JSON.stringify({ jsonrpc: '2.0', id, result, error }));
  });
  const listening = once(server, 'listening');
  server.listen(0, '127.0.0.1');
  await listening;
  t.after(() => new Promise<void>((resolve, reject) => server.close(error => error ? reject(error) : resolve())));
  const address = server.address();
  assert.ok(address && typeof address !== 'string');
  return { requests, url: `http://127.0.0.1:${address.port}/mcp` };
}

test('loads the MCPC catalog once and calls tools with the original session ID', async t => {
  const { requests, url } = await startMcpc(t);
  const { evaluate, base } = await start(t, await temporaryDirectory(t), url);
  const sessions = ['existing-a', 'existing-b'];
  const results = await Promise.all(sessions.map(session => evaluate(`
    const reply = await echo({ items: [{ text: 'hello' }] });
    console.log(JSON.stringify(reply));
    console.log(reply instanceof Object, echo instanceof Function);
    console.log(echo.description, echo.inputSchema.required[0], Object.keys(mcpTools).join(','));
  `, session)));
  for (const [index, result] of results.entries()) {
    assert.equal(result.exception, null);
    const [json, realm, metadata] = result.console.split('\n');
    assert.deepEqual(JSON.parse(json!), {
      content: [{ type: 'text', text: 'result' }],
      structuredContent: { session: sessions[index], args: { items: [{ text: 'hello' }] } },
      isError: false,
    });
    assert.equal(realm, 'true true');
    assert.equal(metadata, 'Echo arguments items echo,console,tool-with-dash');
  }
  const replaced = await fetch(base + '/document', {
    method: 'PUT', headers: { 'Session-Id': 'existing-b', 'Content-Type': 'text/html' }, body: '<main>new</main>',
  });
  assert.equal(replaced.status, 204);
  const next = await evaluate(`console.log((await globalThis['tool-with-dash']()).isError)`, 'existing-b');
  assert.equal(next.exception, null);
  assert.equal(next.console, 'true');
  const listRequests = requests.filter(req => req.method === 'tools/list');
  for (const session of sessions) {
    assert.deepEqual(listRequests.filter(req => req.session === session).map(req => req.params), [{}, { cursor: 'page-2' }]);
  }
  assert.ok(listRequests.every(req => req.filter === undefined && sessions.includes(req.session)));
  const calls = requests.filter(req => req.method === 'tools/call');
  assert.deepEqual(calls.map(req => req.session).sort(), ['existing-a', 'existing-b', 'existing-b']);
  assert.ok(calls.every(req => req.filter === undefined && req.control === undefined && req.spill === 'off'));
  assert.ok(!requests.some(req => req.method === 'initialize' && sessions.includes(req.session)));
});

test('validates MCPC arguments locally, preserves RPC errors, and initializes new sessions in place', async t => {
  const { requests, url } = await startMcpc(t);
  const { evaluate } = await start(t, await temporaryDirectory(t), url);
  const invalid = await evaluate(`echo.inputSchema.properties.items.minItems = 0;
    await echo({ items: [{ text: 'x' }] });`, 'existing-a');
  assert.match(invalid.exception ?? '', /Invalid arguments for echo: arguments\/items\/0\/text/);
  assert.ok(!requests.some(req => req.method === 'tools/call'));

  const rpcError = await evaluate(`await mcpTools.console()`, 'existing-b');
  assert.match(rpcError.exception ?? '', /MCPC error: Tool not enabled for this session/);
  const result = await evaluate(`console.log((await echo({ items: [{ text: 'ok' }] })).structuredContent.session)`, 'new-session');
  assert.equal(result.exception, null);
  assert.equal(result.console, 'new-session');
  assert.deepEqual(requests.filter(req => req.session === 'new-session').map(req => req.method), [
    'tools/list', 'initialize', 'notifications/initialized', 'tools/list', 'tools/list', 'tools/call',
  ]);
});


test('shares the window, DOM and bindings across evaluations of one session', async t => {
  const { evaluate } = await start(t, await temporaryDirectory(t));
  assert.equal((await evaluate(`
    document.body.innerHTML = '<p>A</p><p>B</p>';
    let n = 2;
    const prefix = 'value';
    function double(x) { return x * 2; }
    class Entry { label() { return prefix + double(n); } }
  `)).exception, null);
  const result = await evaluate(`
    $('p').innerText = new Entry().label();
    console.log($('p').textContent, $$('.missing').length);
    console.log(window === globalThis, Array.isArray($$('p')), $('p') instanceof HTMLElement);
    console.log([typeof XMLHttpRequest, typeof WebSocket, typeof fetch, typeof require, typeof process].join(','));
    ++n;
  `);
  assert.equal(result.exception, null);
  assert.equal(result.console, 'value4 0\ntrue true true\nundefined,undefined,undefined,undefined,undefined\n3');
  assert.equal((await evaluate(`typeof n + ':' + document.body.children.length`, 'other')).console, "'undefined:0'");
});

test('supports top-level await and keeps output and mutations before exceptions', async t => {
  const { evaluate, base, headers } = await start(t, await temporaryDirectory(t));
  const asynchronous = await evaluate(`
    let { number: value } = await new Promise(resolve => setTimeout(() => resolve({ number: 7 }), 10));
    function add(x) { return x + value; }
    class Entry { value() { return add(1); } }
    (await(Promise.resolve(new Entry()))).value();
  `);
  assert.equal(asynchronous.exception, null);
  assert.equal(asynchronous.console, '8');
  assert.equal((await evaluate('await(Promise.resolve(add(value)))')).console, '14');
  assert.equal((await evaluate('new Entry().value()')).console, '8');
  assert.equal((await evaluate('for await (var item of [1, 2]) {} item;')).console, '2');
  assert.equal((await evaluate('class Sub extends (await Promise.resolve(Entry)) {} new Sub().value();')).console, '8');
  const failure = await evaluate(`
    console.warn('before');
    document.body.innerText = 'retained';
    await Promise.reject(new TypeError('failed'));
  `);
  assert.equal(failure.console, 'before');
  assert.equal(failure.exception, 'TypeError: failed');
  assert.match((await evaluate('let = ;')).exception ?? '', /^SyntaxError: /);
  const document = await fetch(base + '/document', { headers });
  assert.match(await document.text(), /<body>retained<\/body>/);
});

test('captures console methods and reports the full length of truncated output', async t => {
  const { evaluate } = await start(t, await temporaryDirectory(t));
  const { console: output, exception } = await evaluate(`
    console.group('group');
    console.count('event');
    console.assert(false, 'check');
    console.dir({ key: 42 });
    console.table([{ name: 'row' }]);
    console.time('timer');
    console.timeEnd('timer');
    console.groupEnd();
  `);
  assert.equal(exception, null);
  for (const fragment of ['group', '  event: 1', 'Assertion failed: check', 'key: 42', 'row', 'timer:']) {
    assert.ok(output.includes(fragment), output);
  }
  const long = await evaluate(`console.log('x'.repeat(12_000))`);
  assert.equal(long.length, 12_000);
  assert.equal(long.truncated, true);
  assert.equal(long.console, 'x'.repeat(3_000));
});

test('loads the HTML after restarting and resets the runtime on PUT', async t => {
  const directory = await temporaryDirectory(t);
  const first = await start(t, directory);
  assert.equal((await first.evaluate(`let counter = 1; document.body.innerHTML = '<b>saved</b>';`)).exception, null);
  const files = await readdir(directory);
  assert.equal(files.length, 1);
  assert.match(files[0]!, /^[a-f0-9]{64}\.html$/);
  await first.close();

  const { evaluate, base, headers } = await start(t, directory);
  assert.equal((await evaluate(`console.log($('b').innerText, typeof counter)`)).console, 'saved undefined');
  assert.equal((await evaluate('let old = 1;')).exception, null);
  const replaced = await fetch(base + '/document', {
    method: 'PUT', headers: { ...headers, 'Content-Type': 'text/html; charset=utf-8' },
    body: '<!doctype html><main>new</main><script>window.executed = true</script>',
  });
  assert.equal(replaced.status, 204);
  assert.equal((await evaluate(`console.log($('main').innerText, typeof old, typeof executed)`)).console, 'new undefined undefined');
  assert.deepEqual(await readdir(directory), files);
  const plain = await fetch(base + '/document', { headers: { ...headers, Accept: 'text/plain' } });
  assert.match(plain.headers.get('content-type') ?? '', /^text\/plain/);
  assert.match(await plain.text(), /<main>new<\/main>/);
  assert.equal((await fetch(base + '/document', { headers: { ...headers, Accept: 'image/png' } })).status, 406);
});
test('persists DOM mutations triggered after an evaluation has returned', async t => {
  const directory = await temporaryDirectory(t);
  const { evaluate } = await start(t, directory);
  const result = await evaluate(`void setTimeout(() => { document.body.innerText = 'background'; }, 30);`);
  assert.equal(result.exception, null);
  const files = await readdir(directory);
  const saved = join(directory, files.find(file => file.endsWith('.html'))!);
  const signal = AbortSignal.timeout(3_000);
  while (!(await readFile(saved, 'utf8')).includes('<body>background</body>')) {
    await wait(10, undefined, { signal });
  }
});

test('does not block requests of any session while a request is still incomplete', async t => {
  const { evaluate, base, headers, server } = await start(t, await temporaryDirectory(t));
  const body = JSON.stringify({ script: `document.body.innerText = await Promise.resolve('first');` });
  const arrived = once(server, 'request');
  const first = request(base + '/console', {
    method: 'POST', headers: { ...headers, 'Content-Type': 'application/json', 'Content-Length': Buffer.byteLength(body) },
  });
  t.after(() => first.destroy());
  const firstResponse = once(first, 'response');
  first.flushHeaders();
  await arrived;
  try {
    assert.equal((await evaluate(`document.body.innerText += ' second'; document.body.innerText;`)).console, "' second'");
    assert.equal((await evaluate('1 + 1', 'other')).console, '2');
  } finally {
    first.end(body);
  }
  const [response] = await firstResponse;
  response.resume();
  assert.equal((await evaluate('document.body.innerText')).console, "'first'");
});

test('rejects missing session headers and malformed requests', async t => {
  const { base, headers } = await start(t, await temporaryDirectory(t));
  assert.equal((await fetch(base + '/document')).status, 400);
  for (const body of ['{', '{"script":42}']) {
    const response = await fetch(base + '/console', { method: 'POST', headers, body });
    assert.equal(response.status, 400);
    assert.equal(typeof (await response.json() as { message: unknown }).message, 'string');
  }
});
