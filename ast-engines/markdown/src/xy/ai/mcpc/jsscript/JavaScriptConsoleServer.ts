import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import type { IncomingMessage, Server, ServerResponse } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { DocumentSession } from './DocumentSession.ts';
import { McpcClient } from './McpcClient.ts';
import { ConsoleDocumentServer } from './openapi/ConsoleDocumentServer.ts';
import { Error as ErrorBody } from './openapi/components/Error.ts';
import { Evaluation } from './openapi/request/console/post/json/Evaluation.ts';
import { ConsoleResponse } from './openapi/response/console/ConsoleResponse.ts';
import { EvaluationResult } from './openapi/response/console/code200/json/EvaluationResult.ts';
import { DocumentResponse as GetResponse } from './openapi/response/document/get/DocumentResponse.ts';
import { DocumentResponse as PutResponse } from './openapi/response/document/put/DocumentResponse.ts';

type RequestScope = { request: IncomingMessage; id: string };
type HttpResult = GetResponse | PutResponse | ConsoleResponse;

// The generated responses do not model successful non-JSON bodies.
class HtmlDocument extends GetResponse {
  readonly #html: string;
  readonly #mediaType: string;

  constructor(html: string, mediaType: string) {
    super();
    this.#html = html;
    this.#mediaType = mediaType;
  }

  override get statusCode(): string { return '200'; }
  override get contentType(): string { return `${this.#mediaType}; charset=utf-8`; }
  override body(): string { return this.#html; }
}

export class JavaScriptConsoleServer extends ConsoleDocumentServer {
  readonly #directory: string;
  readonly #mcpc?: McpcClient;
  readonly #sessions = new Map<string, Promise<DocumentSession>>();

  constructor(directory = join(tmpdir(), `xy-ai-js-console-${process.getuid?.() ?? 'local'}`), mcpUrl?: string) {
    super();
    this.#directory = directory;
    if (mcpUrl !== undefined) this.#mcpc = new McpcClient(mcpUrl);
  }

  override start(port = 8790): Promise<Server> {
    const server = createServer((request, response) => { void this.handle(request, response); });
    server.once('close', () => {
      for (const session of this.#sessions.values()) void session.then(value => value.close(), () => {});
      this.#sessions.clear();
    });
    return new Promise((resolve, reject) => {
      server.once('error', reject);
      server.listen(port, '127.0.0.1', () => {
        server.off('error', reject);
        resolve(server);
      });
    });
  }

  override async handle(request: IncomingMessage, response: ServerResponse): Promise<void> {
    const path = (request.url ?? '/').split('?', 1)[0]!;
    const method = request.method;
    const evaluate = method === 'POST' && ConsoleDocumentServer.PATTERN_EVALUATE.test(path);
    const getDocument = method === 'GET' && ConsoleDocumentServer.PATTERN_GETDOCUMENT.test(path);
    const setDocument = method === 'PUT' && ConsoleDocumentServer.PATTERN_SETDOCUMENT.test(path);
    if (!evaluate && !getDocument && !setDocument) return super.handle(request, response);
    const id = request.headers['session-id'];
    if (typeof id !== 'string' || id.trim() === '') {
      request.resume();
      send(response, 400, 'application/json', new ErrorBody({ message: 'Session-Id is required' }).toString());
      return;
    }
    const scope = { request, id };
    try {
      const completed = getDocument ? await this.getDocument(scope)
        : setDocument ? await this.setDocument(scope) : await this.#evaluateRequest(scope);
      send(response, Number(completed.statusCode), completed.contentType, completed.body());
    } catch (error) {
      if (response.destroyed) return;
      console.error('JavaScript console request failed:', error);
      send(response, 500, 'application/json', new ErrorBody({ message: 'Console request failed' }).toString());
    }
  }

  async #evaluateRequest(scope: RequestScope): Promise<ConsoleResponse> {
    const body = await readBody(scope.request);
    let evaluation: Evaluation;
    try {
      evaluation = Evaluation.fromString(body);
    } catch {
      return badRequest(new ConsoleResponse(), 'Expected a JSON request body');
    }
    return this.evaluate(evaluation, scope);
  }

  override async evaluate(request: Evaluation, scope?: RequestScope): Promise<ConsoleResponse> {
    const response = new ConsoleResponse();
    if (!scope) return badRequest(response, 'Session-Id is required');
    const script = request.getScript();
    if (typeof script !== 'string') return badRequest(response, 'script must be a string');
    const session = await this.#session(scope);
    response.setCode200(new EvaluationResult(await session.evaluate(script)));
    return response;
  }

  override async getDocument(scope?: RequestScope): Promise<GetResponse> {
    if (!scope) return badRequest(new GetResponse(), 'Session-Id is required');
    const mediaType = documentType(scope.request.headers.accept);
    if (!mediaType) {
      const response = new GetResponse();
      response.setCode406(new ErrorBody({ message: 'Available formats: text/html, text/plain' }));
      return response;
    }
    return new HtmlDocument((await this.#session(scope)).html, mediaType);
  }

  override async setDocument(scope?: RequestScope): Promise<PutResponse> {
    if (!scope) return badRequest(new PutResponse(), 'Session-Id is required');
    const contentType = scope.request.headers['content-type']?.split(';', 1)[0]?.trim().toLowerCase();
    if (contentType && contentType !== 'text/html' && contentType !== 'text/plain') {
      scope.request.resume();
      return badRequest(new PutResponse(), 'Expected an HTML document');
    }
    const html = await readBody(scope.request);
    await (await this.#session(scope)).replace(html);
    return PutResponse.fromResponse('', 204, null);
  }

  #session({ id }: RequestScope): Promise<DocumentSession> {
    const existing = this.#sessions.get(id);
    if (existing) return existing;
    const filename = `${createHash('sha256').update(id).digest('hex')}.html`;
    const mcpc = this.#mcpc;
    const session = DocumentSession.open(join(this.#directory, filename),
      mcpc && (context => mcpc.install(context, id))).catch(error => {
      if (this.#sessions.get(id) === session) this.#sessions.delete(id);
      throw error;
    });
    this.#sessions.set(id, session);
    return session;
  }
}

function badRequest<T extends HttpResult>(response: T, message: string): T {
  response.setCode400(new ErrorBody({ message }));
  return response;
}

async function readBody(request: IncomingMessage): Promise<string> {
  const chunks: Buffer[] = [];
  for await (const chunk of request as AsyncIterable<Buffer>) chunks.push(chunk);
  return Buffer.concat(chunks).toString('utf8');
}

function documentType(accept = '*/*'): string | undefined {
  const ranges = accept.toLowerCase().split(',').map(range => {
    const [type, ...parameters] = range.trim().split(';');
    const quality = parameters.map(parameter => parameter.trim()).find(parameter => parameter.startsWith('q='));
    const q = quality === undefined ? 1 : Number(quality.slice(2));
    return { type: type?.trim(), q: q >= 0 && q <= 1 ? q : 0 };
  });
  const quality = (type: string) => [type, 'text/*', '*/*']
    .map(candidate => ranges.find(range => range.type === candidate)?.q)
    .find(q => q !== undefined) ?? 0;
  const html = quality('text/html');
  const plain = quality('text/plain');
  return html > 0 && html >= plain ? 'text/html' : plain > 0 ? 'text/plain' : undefined;
}

function send(response: ServerResponse, status: number, contentType: string | null, body: string): void {
  const headers: Record<string, string | number> = {
    'Cache-Control': 'no-store',
    'Content-Security-Policy': "sandbox; default-src 'none'",
    'X-Content-Type-Options': 'nosniff',
  };
  if (status !== 204) headers['Content-Length'] = Buffer.byteLength(body);
  if (contentType) headers['Content-Type'] = contentType;
  response.writeHead(status, headers);
  response.end(body);
}
