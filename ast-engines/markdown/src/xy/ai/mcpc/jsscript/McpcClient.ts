import { randomUUID } from 'node:crypto';
import { Script } from 'node:vm';
import type { Context } from 'node:vm';
import { Ajv } from 'ajv';
import type { ValidateFunction } from 'ajv';
import { Ajv2020 } from 'ajv/dist/2020.js';

type JsonObject = Record<string, unknown>;
type Tool = { name: string; description?: string; inputSchema: JsonObject; outputSchema?: JsonObject };
type Dispatch = (name: string, args: string) => Promise<string>;

const sessionHeader = 'X-MCPC-SESSION-ID';
const spillHeader = 'X-MCPC-SPILL';
const protocolVersion = '2025-11-25';
const notInitialized = -32002;
const validationOptions = { allErrors: true, ownProperties: true, addUsedSchema: false, strict: false, validateFormats: false };

const installTools = new Script(`(catalog, dispatch) => {
  const { parse, stringify } = JSON;
  const tools = Object.create(null);
  for (const { name, description, inputSchema, outputSchema } of parse(catalog)) {
    const tool = async (args = {}) => {
      const serialized = stringify(args);
      if (serialized === undefined) throw new TypeError('Expected JSON tool arguments');
      const [ok, value] = parse(await dispatch(name, serialized));
      if (!ok) throw new Error(value);
      return value;
    };
    Object.defineProperties(tool, {
      name: { value: name },
      description: { value: description },
      inputSchema: { value: inputSchema },
      outputSchema: { value: outputSchema },
    });
    tools[name] = Object.freeze(tool);
    if (name !== 'mcpTools' && !(name in globalThis)) {
      Object.defineProperty(globalThis, name, { value: tool });
    }
  }
  Object.defineProperty(globalThis, 'mcpTools', { value: Object.freeze(tools) });
}`);

function isObject(value: unknown): value is JsonObject {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

class RpcError extends Error {
  readonly code: unknown;

  constructor(error: JsonObject) {
    super(`MCPC error: ${String(error['message'])}`);
    this.code = error['code'];
  }
}

export class McpcClient {
  readonly #url: URL;
  readonly #draft2020 = new Ajv2020(validationOptions);
  readonly #draft7 = new Ajv(validationOptions);
  readonly #validators = new Map<Tool, ValidateFunction>();
  readonly #initializing = new Map<string, Promise<string>>();
  readonly #catalogs = new Map<string, Promise<Map<string, Tool>>>()
readonly #tools = new Map<string, Tool>();;;;

  constructor(url: string) {
    this.#url = new URL(url);
    if (!['http:', 'https:'].includes(this.#url.protocol) || this.#url.searchParams.has(sessionHeader)
        || this.#url.searchParams.has('sessionID')) {
      throw new Error('MCPC URL must be an HTTP(S) endpoint without a session ID');
    }
  }

  async install(context: Context, sessionId: string): Promise<void> {
    let discovery = this.#catalogs.get(sessionId);
    if (!discovery) {
      const pending = discovery = this.#discover(sessionId);
      this.#catalogs.set(sessionId, pending);
      pending.catch(() => {
        if (this.#catalogs.get(sessionId) === pending) this.#catalogs.delete(sessionId);
      });
    }
    const catalog = await discovery;
    const install = installTools.runInContext(context) as (catalog: string, dispatch: Dispatch) => void;
    install(JSON.stringify([...catalog.values()]), async (name, args) => {
      try {
        const tool = catalog.get(name)!;
        return JSON.stringify([true, await this.#call(sessionId, tool, JSON.parse(args))]);
      } catch (error) {
        return JSON.stringify([false, error instanceof Error ? error.message : String(error)]);
      }
    });
  }

  async #discover(sessionId: string): Promise<Map<string, Tool>> {
    const headers = { [sessionHeader]: sessionId };
    let version: string | undefined;
    const list = async (params: JsonObject): Promise<unknown> => {
      try {
        return await this.#request(headers, 'tools/list', params, version);
      } catch (error) {
        if (version !== undefined || !(error instanceof RpcError) || error.code !== notInitialized) throw error;
        version = await this.#initialize(headers);
        return this.#request(headers, 'tools/list', params, version);
      }
    };
    const catalog = new Map<string, Tool>();
    const cursors = new Set<string>();
    let cursor: string | undefined;
    do {
      const result = await list(cursor === undefined ? {} : { cursor });
      if (!isObject(result) || !Array.isArray(result['tools'])) throw new Error('Invalid MCPC tools/list result');
      for (const tool of result['tools']) {
        if (!isObject(tool) || typeof tool['name'] !== 'string' || !tool['name'] || !isObject(tool['inputSchema'])) {
          throw new Error('Invalid MCPC tool definition');
        }
        const name = tool['name'];
        const inputSchema = tool['inputSchema'];
        const { description, outputSchema } = tool;
        if (catalog.has(name)) throw new Error(`Duplicate MCPC tool: ${name}`);
        let known = this.#tools.get(name);
        if (!known) {
          known = {
            name, description: typeof description === 'string' ? description : undefined, inputSchema,
            outputSchema: isObject(outputSchema) ? outputSchema : undefined,
          };
          this.#tools.set(name, known);
        }
        catalog.set(name, known);
      }
      const next = result['nextCursor'];
      if (next !== undefined && (typeof next !== 'string' || cursors.has(next))) {
        throw new Error('Invalid MCPC tools/list cursor');
      }
      cursor = next;
      if (cursor !== undefined) cursors.add(cursor);
    } while (cursor !== undefined);
    return catalog;
  }

  async #call(sessionId: string, tool: Tool, args: unknown): Promise<unknown> {
    const ajv = /^https?:\/\/json-schema\.org\/draft-07\/schema#?$/.test(String(tool.inputSchema['$schema']))
      ? this.#draft7 : this.#draft2020;
    if (!isObject(args)) throw new TypeError(`Invalid arguments for ${tool.name}: expected a JSON object`);
    let validate = this.#validators.get(tool);
    if (!validate) {
      if (tool.inputSchema['$async']) throw new Error(`Unsupported asynchronous schema for ${tool.name}`);
      validate = ajv.compile(tool.inputSchema);
      this.#validators.set(tool, validate);
    }
    if (!validate(args)) {
      throw new TypeError(`Invalid arguments for ${tool.name}: ${ajv.errorsText(validate.errors, { dataVar: 'arguments' })}`);
    }

    const headers = { [sessionHeader]: sessionId, [spillHeader]: 'off' };
    const params = { name: tool.name, arguments: args };
    const pending = this.#initializing.get(sessionId);
    if (pending) return this.#request(headers, 'tools/call', params, await pending);
    try {
      return await this.#request(headers, 'tools/call', params);
    } catch (error) {
      if (!(error instanceof RpcError) || error.code !== notInitialized) throw error;
      let initialization = this.#initializing.get(sessionId);
      if (!initialization) {
        initialization = this.#initialize(headers).finally(() => this.#initializing.delete(sessionId));
        this.#initializing.set(sessionId, initialization);
      }
      return this.#request(headers, 'tools/call', params, await initialization);
    }
  }

  async #initialize(headers: Record<string, string>): Promise<string> {
    const result = await this.#request(headers, 'initialize', {
      protocolVersion, capabilities: {}, clientInfo: { name: 'JavaScript console', version: '1.0' },
    });
    if (!isObject(result) || typeof result['protocolVersion'] !== 'string') {
      throw new Error('Invalid MCPC initialize result');
    }
    const version = result['protocolVersion'];
    await this.#request(headers, 'notifications/initialized', {}, version, true);
    return version;
  }

  async #request(
    headers: Record<string, string>, method: string, params: JsonObject, version?: string, notification = false,
  ): Promise<unknown> {
    const id = notification ? undefined : randomUUID();
    const response = await fetch(this.#url, {
      method: 'POST',
      headers: {
        ...headers, ...(version === undefined ? {} : { 'MCP-Protocol-Version': version }),
        'Content-Type': 'application/json', Accept: 'application/json',
      },
      body: JSON.stringify({ jsonrpc: '2.0', id, method, params }),
      redirect: 'error', signal: AbortSignal.timeout(120_000),
    });
    if (!response.ok) {
      await response.body?.cancel();
      throw new Error(`MCPC ${method} returned HTTP ${response.status}`);
    }
    if (notification) {
      await response.body?.cancel();
      return;
    }
    const message: unknown = await response.json();
    if (!isObject(message) || message['jsonrpc'] !== '2.0' || message['id'] !== id) {
      throw new Error(`Invalid MCPC ${method} response`);
    }
    if (isObject(message['error'])) throw new RpcError(message['error']);
    if (!Object.hasOwn(message, 'result')) throw new Error(`Missing MCPC ${method} result`);
    return message['result'];
  }
}
