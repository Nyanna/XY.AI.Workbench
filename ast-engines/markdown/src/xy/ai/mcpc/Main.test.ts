import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { on, once } from 'node:events';
import { createInterface } from 'node:readline';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

test('starts both HTTP servers in the same process on different ports', async t => {
  const child = spawn(process.execPath, [fileURLToPath(new URL('./Main.ts', import.meta.url)), '0', '0', '--mcp-url=http://127.0.0.1:1/mcp'], {
    env: { ...process.env, HOST: '127.0.0.1', WORKERS: '0' },
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  const exited = once(child, 'close');
  t.after(async () => {
    child.kill();
    await exited;
  });
  const lines = createInterface({ input: child.stdout });
  const signal = AbortSignal.timeout(10_000);
  let astPort: string | undefined;
  let consolePort: string | undefined;
  for await (const [line] of on(lines, 'line', { close: ['close'], signal })) {
    astPort ??= /ast engine listening on port (\d+)/.exec(line)?.[1];
    consolePort ??= /console listening on 127\.0\.0\.1:(\d+)/.exec(line)?.[1];
    if (astPort && consolePort) break;
  }
  assert.ok(astPort && consolePort);
  assert.notEqual(astPort, consolePort);
  const wrongServer = await fetch(`http://127.0.0.1:${astPort}/document`, { signal });
  assert.equal(wrongServer.status, 404);
  const console = await fetch(`http://127.0.0.1:${consolePort}/document`, { signal });
  assert.equal(console.status, 400);
  assert.deepEqual(await console.json(), { message: 'Session-Id is required' });
});

test('starts the standalone Markdown AST server', async t => {
  const child = spawn(process.execPath, ['src/xy/ai/mcpc/ast/engine/Main.ts', '0'], {
    cwd: new URL('../../../../', import.meta.url),
    env: { ...process.env, HOST: '127.0.0.1', WORKERS: '0' },
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  const exited = once(child, 'close');
  t.after(async () => {
    child.kill();
    await exited;
  });

  const lines = createInterface({ input: child.stdout });
  const signal = AbortSignal.timeout(10_000);
  let port: string | undefined;
  for await (const [line] of on(lines, 'line', { close: ['close'], signal })) {
    port = /ast engine listening on port (\d+)/.exec(line)?.[1];
    if (port) break;
  }
  assert.ok(port, 'The standalone AST server did not start');
  const baseUrl = `http://127.0.0.1:${port}`;
  const info = await fetch(`${baseUrl}/info`, { signal });
  assert.equal(info.status, 200);
  assert.deepEqual(await info.json(), { name: 'markdown-remark', validatesSyntax: false });
  const document = await fetch(`${baseUrl}/document`, { signal });
  assert.equal(document.status, 404);
});
