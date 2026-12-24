import { AsyncLocalStorage } from 'node:async_hooks';
import { Console } from 'node:console';
import { randomUUID } from 'node:crypto';
import { mkdir, readFile, rename, rm, writeFile } from 'node:fs/promises';
import { dirname } from 'node:path';
import { Writable } from 'node:stream';
import { inspect, types } from 'node:util';
import { Script } from 'node:vm';
import type { Context } from 'node:vm';
import { JSDOM, VirtualConsole } from 'jsdom';
import { wrapTopLevelAwait } from './TopLevelAwait.ts';

type InstallBindings = (context: Context) => Promise<void>;

const outputLimit = 10_000;
const scriptOptions = { filename: 'console.js' };
const runOptions = { timeout: 1_000 };
const inspectOptions = { colors: false, customInspect: false };
const consoleMethods = [
  'assert', 'count', 'countReset', 'debug', 'dir', 'dirxml', 'error', 'group',
  'groupCollapsed', 'groupEnd', 'info', 'log', 'table', 'time', 'timeEnd', 'timeLog', 'trace', 'warn',
] as const;

class Transcript {
  text = '';
  length = 0;

  append(chunk: string): void {
    this.text += chunk.slice(0, Math.max(0, outputLimit - this.length));
    this.length += chunk.length;
  }
}

class ConsolePage {
  readonly dom: JSDOM;
  readonly context: Context;
  readonly close: () => void;
  readonly #output = new AsyncLocalStorage<{ transcript: Transcript; console: Console; active: boolean }>();
  readonly #installBindings?: InstallBindings;
  #bindingsReady?: Promise<void>;

  constructor(html: string, installBindings?: InstallBindings) {
    this.#installBindings = installBindings;
    this.dom = new JSDOM(html, { runScripts: 'outside-only', virtualConsole: new VirtualConsole() });
    this.context = this.dom.getInternalVMContext();
    this.close = this.dom.window.close.bind(this.dom.window);
    const install = new Script(`(write, clear) => {
      for (const name of ['XMLHttpRequest', 'WebSocket', 'fetch', 'require', 'process']) {
        delete globalThis[name];
      }
      globalThis.$ = selector => document.querySelector(selector);
      globalThis.$$ = selector => Array.from(document.querySelectorAll(selector));
      Object.defineProperty(HTMLElement.prototype, 'innerText', {
        configurable: true,
        get() { return this.textContent; },
        set(value) { this.textContent = value; },
      });
      globalThis.console = Object.fromEntries(${JSON.stringify(consoleMethods)}.map(name => [name, (...args) => {
        write(name, args);
      }]));
      Object.assign(console, { clear: () => { clear(); }, profile() {}, profileEnd() {}, timeStamp() {} });
    }`).runInContext(this.context) as (
      write: (name: typeof consoleMethods[number], args: unknown[]) => void, clear: () => void,
    ) => void;
    install((name, args) => {
      const output = this.#output.getStore();
      if (output?.active) (output.console[name] as (...values: unknown[]) => void).apply(output.console, args);
    }, () => {
      const output = this.#output.getStore();
      if (output?.active) {
        output.transcript.text = '';
        output.transcript.length = 0;
      }
    });
  }

  evaluate(source: string): Promise<EvaluationOutput> {
    const transcript = new Transcript();
    const stream = new Writable({
      decodeStrings: false,
      write: (chunk: string, _encoding, done) => {
        transcript.append(chunk);
        done();
      },
    });
    const output = { transcript, console: new Console({ stdout: stream, stderr: stream, inspectOptions }), active: true };
    return this.#output.run(output, async () => {
      let exception: string | null = null;
      try {
        if (this.#installBindings) {
          this.#bindingsReady ??= this.#installBindings(this.context).catch(error => {
            this.#bindingsReady = undefined;
            throw error;
          });
          await this.#bindingsReady;
        }
        let wrapped: string | undefined;
        if (/\bawait\b/.test(source)) {
          try {
            wrapped = wrapTopLevelAwait(source);
          } catch {
            // Let V8 report syntax errors in the original input.
          }
        }
        const script = new Script(wrapped ?? source, scriptOptions);
        let value: unknown = script.runInContext(this.context, runOptions);
        if (wrapped !== undefined) value = (await (value as Promise<{ value: unknown } | undefined>))?.value;
        else if (types.isPromise(value)) void Promise.resolve(value).catch(() => {});
        if (value !== undefined) transcript.append(inspect(value, inspectOptions) + '\n');
      } catch (error) {
        exception = formatException(error);
      } finally {
        output.active = false;
      }
      const { text, length } = transcript;
      const size = Math.max(0, length - 1);
      return { console: text.slice(0, size), truncated: size > outputLimit, length: size, exception };
    });
  }
}

export type EvaluationOutput = {
  console: string;
  truncated: boolean;
  length: number;
  exception: string | null;
};

function formatException(error: unknown): string {
  try {
    if (error !== null && typeof error === 'object' && 'message' in error) {
      const name = 'name' in error && typeof error.name === 'string' ? error.name : 'Error';
      return `${name}: ${String(error.message)}`;
    }
    return `Error: ${String(error)}`;
  } catch {
    return 'Error: Unable to display the thrown value';
  }
}

export class DocumentSession {
  readonly #file: string;
  readonly #installBindings?: InstallBindings;
  #page: ConsolePage;
  #savedHtml: string | undefined;
  #observer?: MutationObserver;
  #writing = Promise.resolve();
  readonly #evaluations = new Set<Promise<EvaluationOutput>>();
  #replacement?: Promise<void>;
  #replacementQueue = Promise.resolve();

  private constructor(file: string, html?: string, installBindings?: InstallBindings) {
    this.#file = file;
    this.#installBindings = installBindings;
    this.#page = new ConsolePage(html ?? '<!doctype html>', installBindings);
    this.#savedHtml = html;
  }

  static async open(file: string, installBindings?: InstallBindings): Promise<DocumentSession> {
    let html: string | undefined;
    try {
      html = await readFile(file, 'utf8');
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
    }
    const session = new DocumentSession(file, html, installBindings);
    try {
      await session.#save(session.html);
      session.#observe();
    } catch (error) {
      session.close();
      throw error;
    }
    return session;
  }

  get html(): string {
    return this.#page.dom.serialize();
  }

  async evaluate(source: string): Promise<EvaluationOutput> {
    while (this.#replacement) await this.#replacement.catch(() => {});
    const evaluation = this.#page.evaluate(source).finally(() => this.#save(this.html));
    this.#evaluations.add(evaluation);
    try {
      return await evaluation;
    } finally {
      this.#evaluations.delete(evaluation);
    }
  }

  replace(html: string): Promise<void> {
    const replacement = this.#replacementQueue.then(async () => {
      // A pending reset must not stop an evaluation that an active script awaits.
      while (this.#evaluations.size) await Promise.allSettled(this.#evaluations);
      this.#replacement = this.#replacePage(html);
      try {
        await this.#replacement;
      } finally {
        this.#replacement = undefined;
      }
    });
    this.#replacementQueue = replacement.catch(() => {});
    return replacement;
  }

  async #replacePage(html: string): Promise<void> {
    const page = new ConsolePage(html, this.#installBindings);
    try {
      await this.#save(page.dom.serialize());
      this.close();
      this.#page = page;
      this.#observe();
    } catch (error) {
      page.close();
      throw error;
    }
  }

  close(): void {
    this.#observer?.disconnect();
    this.#page.close();
  }

  #observe(): void {
    const { window } = this.#page.dom;
    const observer = new window.MutationObserver(() => {
      if (this.#evaluations.size || this.#replacement) return;
      void this.#save(this.html).catch(error => console.error('Could not save console document:', error));
    });
    observer.observe(window.document, { subtree: true, childList: true, attributes: true, characterData: true });
    this.#observer = observer;
  }

  #save(html: string): Promise<void> {
    const save = this.#writing.then(() => this.#write(html));
    this.#writing = save.catch(() => {});
    return save;
  }

  async #write(html: string): Promise<void> {
    if (html === this.#savedHtml) return;
    await mkdir(dirname(this.#file), { recursive: true, mode: 0o700 });
    const pending = `${this.#file}.${randomUUID()}.tmp`;
    try {
      await writeFile(pending, html, { encoding: 'utf8', mode: 0o600, flag: 'wx' });
      await rename(pending, this.#file);
      this.#savedHtml = html;
    } finally {
      await rm(pending, { force: true });
    }
  }
}
