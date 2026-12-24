"""Tests for ``mcp_search`` / ``mcp_usage`` / ``mcp_call`` against local fake MCP and REST servers."""
from __future__ import annotations
import json
import os
import queue
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any
from urllib.parse import parse_qs, urlparse
import pytest
from xy.ai.mcpc.server.session import Session
from xy.ai.mcpc.tools.mcp.client import McpClient, SseMcpClient
from xy.ai.mcpc.tools.mcp_call import MAX_INLINE_CHARS, McpCallTool
from xy.ai.mcpc.tools.mcp_hub import McpCatalog, McpHubError
from xy.ai.mcpc.tools.mcp_hub.config import load_mcps
from xy.ai.mcpc.tools.mcp_search import McpSearchTool
from xy.ai.mcpc.tools.mcp_usage import McpUsageTool
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.tool_registry import ToolRegistry
TOOLS_PAGE_1 = [{'name': 'echo',
                 'description': 'Echo the arguments back.\nSecond line.',
                 'inputSchema': {'type': 'object',
                                 'properties': {'text': {'type': 'string'}},
                                 'required': ['text']}},
                {'name': 'big',
                 'description': 'Return a large document.',
                 'inputSchema': {'type': 'object'}}]
TOOLS_PAGE_2 = [
    {
        'name': 'plain', 'description': 'Return plain text.', 'inputSchema': {
            'type': 'object'}}, {
                'name': 'jsontext', 'description': 'Return JSON serialised into text.', 'inputSchema': {
                    'type': 'object'}}, {
                        'name': 'fail', 'description': 'Always fails.', 'inputSchema': {
                            'type': 'object'}}, {
                                'name': 'secret', 'description': 'Not for everyone.', 'inputSchema': {
                                    'type': 'object'}}]
BIG_DOCUMENT = {'items': list(range(2000))}

def _rpc(message: dict[str, Any]) -> dict[str, Any] | None:
    method, params, msg_id = (message.get('method'), message.get('params') or {}, message.get('id'))
    if msg_id is None:
        return None
    if method == 'initialize':
        result: dict[str, Any] = {'protocolVersion': '2025-06-18', 'capabilities': {}, 'serverInfo': {'name': 'fake'}}
    elif method == 'tools/list':
        if params.get('cursor') == 'page2':
            result = {'tools': TOOLS_PAGE_2}
        else:
            result = {'tools': TOOLS_PAGE_1, 'nextCursor': 'page2'}
    elif method == 'tools/call':
        result = _call_result(params['name'], params.get('arguments') or {})
    else:
        return {'jsonrpc': '2.0', 'id': msg_id, 'error': {'code': -32601, 'message': 'no such method'}}
    return {'jsonrpc': '2.0', 'id': msg_id, 'result': result}

def _call_result(name: str, arguments: dict[str, Any]) -> dict[str, Any]:
    """# noqa: E731"""
    text = lambda value: {'content': [{'type': 'text', 'text': value}]}
    if name == 'echo':
        return {**text('echo'), 'structuredContent': {'echo': arguments}}
    if name == 'big':
        return text(json.dumps(BIG_DOCUMENT))
    if name == 'plain':
        return text('hello')
    if name == 'jsontext':
        return text(json.dumps({'nested': {'values': [1, 2, 3]}}))
    if name == 'fail':
        return {**text('boom'), 'isError': True}
    return {**text('{}'), 'structuredContent': {'secret': True}}

class FakeServer:
    """Streamable HTTP MCP at ``/mcp``, legacy SSE MCP at ``/sse`` and a REST API below ``/v1``."""

    def __init__(self) -> None:
        self.methods: list[str] = []
        self.rest_requests: list[dict[str, Any]] = []
        self.stop = threading.Event()
        self._streams: dict[str, queue.Queue[str | None]] = {}
        self._counter = 0
        self._lock = threading.Lock()
        server = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = 'HTTP/1.1'

            def log_message(self, *args: Any) -> None:
                return

            def _body(self) -> bytes:
                return self.rfile.read(int(self.headers.get('Content-Length') or 0))

            def _send(self, status: int, body: bytes=b'', content_type: str='application/json', headers: dict[str, str] | None=None) -> None:
                self.send_response(status)
                self.send_header('Content-Type', content_type)
                self.send_header('Content-Length', str(len(body)))
                for key, value in (headers or {}).items():
                    self.send_header(key, value)
                self.end_headers()
                self.wfile.write(body)

            def do_GET(self) -> None:
                parsed = urlparse(self.path)
                if parsed.path == '/sse':
                    server.serve_stream(self)
                else:
                    server.serve_rest(self, 'GET', parsed, b'')

            def do_POST(self) -> None:
                parsed = urlparse(self.path)
                body = self._body()
                if parsed.path == '/mcp':
                    message = json.loads(body)
                    server.methods.append(message.get('method', ''))
                    reply = _rpc(message)
                    if reply is None:
                        self._send(202)
                    else:
                        self._send(200, json.dumps(reply).encode(), headers={'Mcp-Session-Id': 's1'})
                elif parsed.path == '/messages':
                    message = json.loads(body)
                    server.methods.append(message.get('method', ''))
                    reply = _rpc(message)
                    if reply is not None:
                        server._streams[parse_qs(parsed.query)['sid'][0]].put(json.dumps(reply))
                    self._send(202, b'Accepted', 'text/plain')
                else:
                    server.serve_rest(self, 'POST', parsed, body)

            def do_DELETE(self) -> None:
                server.serve_rest(self, 'DELETE', urlparse(self.path), b'')
        self.httpd = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.httpd.daemon_threads = True
        self.base = f'http://127.0.0.1:{self.httpd.server_address[1]}'
        self._thread = threading.Thread(target=self.httpd.serve_forever, daemon=True)
        self._thread.start()

    def serve_stream(self, handler: BaseHTTPRequestHandler) -> None:
        with self._lock:
            self._counter += 1
            sid = str(self._counter)
            events: queue.Queue[str | None] = queue.Queue()
            self._streams[sid] = events
        handler.send_response(200)
        handler.send_header('Content-Type', 'text/event-stream')
        handler.send_header('Connection', 'close')
        handler.end_headers()
        handler.close_connection = True
        try:
            handler.wfile.write(f'event: endpoint\ndata: /messages?sid={sid}\n\n'.encode())
            handler.wfile.flush()
            while not self.stop.is_set():
                try:
                    data = events.get(timeout=0.05)
                except queue.Empty:
                    handler.wfile.write(b': ping\n\n')
                    handler.wfile.flush()
                    continue
                handler.wfile.write(f'event: message\ndata: {data}\n\n'.encode())
                handler.wfile.flush()
        except OSError:
            pass

    def serve_rest(self, handler: BaseHTTPRequestHandler, method: str, parsed: Any, body: bytes) -> None:
        """# type: ignore[attr-defined]"""
        send = handler._send
        path = parsed.path.removeprefix('/v1')
        self.rest_requests.append({'method': method, 'path': path, 'query': parse_qs(
            parsed.query), 'token': handler.headers.get('X-Token'), 'body': body})
        if method == 'GET' and path.startswith('/pets/'):
            payload = {
                'id': path.rsplit(
                    '/',
                    1)[1],
                'verbose': parse_qs(
                        parsed.query).get('verbose'),
                'token': handler.headers.get('X-Token'),
                'auth': handler.headers.get('Authorization')}
            send(200, json.dumps(payload).encode())
        elif method == 'POST' and path == '/pets':
            send(201, json.dumps({'created': json.loads(body)}).encode())
        elif method == 'GET' and path == '/text':
            send(200, b'plain text', 'text/plain')
        elif method == 'DELETE' and path.startswith('/pets/'):
            send(204)
        else:
            send(404, b'nope', 'text/plain')

    def close(self) -> None:
        self.stop.set()
        self.httpd.shutdown()
        self.httpd.server_close()

@pytest.fixture
def server():
    fake = FakeServer()
    yield fake
    fake.close()

def _write_config(root: Path, mcps: dict[str, Any], **top: Any) -> Path:
    path = root / 'commands.json'
    path.write_text(json.dumps({'commands': {}, 'mcps': mcps, **top}), encoding='utf-8')
    return path

def _http(server: FakeServer, **extra: Any) -> dict[str, Any]:
    return {'protocol': 'http', 'url': f'{server.base}/mcp', **extra}

def _run(tool: Any, session: Session, *items: dict[str, Any]) -> Any:
    return tool.handle(ToolContext(session=session, arguments={'items': list(items)}))

@pytest.fixture
def catalog():
    instance = McpCatalog()
    yield instance
    instance.close()

@pytest.fixture
def session() -> Session:
    return Session(id='mcp-tools')
'# --- configuration -------------------------------------------------------------------------------'

def test_load_mcps_parses_all_protocols(tmp_path: Path):
    schema = tmp_path / 'api.yaml'
    _write_config(tmp_path,
                  {'a': {'protocol': 'http',
                         'url': 'http://h/mcp',
                         'headers': {'X': '$MCP_TEST_VALUE'},
                         'allow': ['one']},
                   'b': {'protocol': 'sse',
                         'url': 'http://h/sse',
                         'deny': ['two'],
                         'spill_to_disk': False,
                         'timeout': 5},
                      'c': {'protocol': 'openapi',
                            'schema': str(schema),
                            'host': 'http://h/v1'}},
                  spill_to_disk=False)
    os.environ['MCP_TEST_VALUE'] = 'expanded'
    try:
        specs = load_mcps(str(tmp_path))
    finally:
        del os.environ['MCP_TEST_VALUE']
    assert specs['a'].headers == {'X': 'expanded'}
    assert specs['a'].permits('one') and (not specs['a'].permits('other'))
    assert specs['b'].permits('other') and (not specs['b'].permits('two'))
    assert specs['b'].timeout == 5.0
    assert specs['b'].spill_to_disk is False
    assert specs['c'].url == 'http://h/v1' and specs['c'].schema == str(schema)
    assert specs['a'].spill_to_disk is False

def test_load_mcps_without_section_is_empty(tmp_path: Path):
    (tmp_path / 'commands.json').write_text('{"commands": {}}', encoding='utf-8')
    assert load_mcps(str(tmp_path)) == {}

@pytest.mark.parametrize('mcps', [{'a': {'protocol': 'ftp', 'url': 'x'}}, {'a': {'protocol': 'http'}}, {'a': {'protocol': 'http', 'url': 'x', 'allow': ['a'], 'deny': ['b']}}, {'a': {'protocol': 'http', 'url': 'x', 'allow': 'a'}}, {'a': {'protocol': 'http', 'url': 'x', 'timeout': 0}}, {'a': {'protocol': 'http', 'url': 'x', 'headers': {'k': 1}}}, {'a/b': {'protocol': 'http', 'url': 'x'}}, {'a': {'protocol': 'openapi', 'schema': 'relative.yaml', 'host': 'h'}}, {'a': {'protocol': 'openapi', 'schema': '/abs.yaml'}}, {'a': 'text'}])
def test_load_mcps_rejects_invalid_entries(tmp_path: Path, mcps: dict[str, Any]):
    _write_config(tmp_path, mcps)
    with pytest.raises(McpHubError):
        load_mcps(str(tmp_path))

def test_load_mcps_requires_file_and_absolute_root(tmp_path: Path):
    with pytest.raises(McpHubError):
        load_mcps(str(tmp_path))
    with pytest.raises(McpHubError):
        load_mcps('relative/root')
'# --- clients -------------------------------------------------------------------------------------'

def test_http_client_lists_all_pages_and_calls(server: FakeServer):
    client = McpClient(f'{server.base}/mcp')
    names = [t['name'] for t in client.list_tools()]
    assert names == ['echo', 'big', 'plain', 'jsontext', 'fail', 'secret']
    result = client.call_tool('echo', {'text': 'x'})
    assert result['structuredContent'] == {'echo': {'text': 'x'}}

def test_sse_client_lists_calls_and_reconnects(server: FakeServer):
    client = SseMcpClient(f'{server.base}/sse', timeout=5)
    try:
        assert len(client.list_tools()) == 6
        assert client.call_tool('plain', {})['content'][0]['text'] == 'hello'
        client.close()
        assert client.call_tool('plain', {})['content'][0]['text'] == 'hello'
    finally:
        client.close()
    assert server.methods.count('initialize') == 2
'# --- mcp_search ----------------------------------------------------------------------------------'

@pytest.mark.parametrize('protocol', ['http', 'sse'])
def test_search_lists_filters_and_does_not_repeat(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session, protocol: str):
    path = 'mcp' if protocol == 'http' else 'sse'
    _write_config(tmp_path, {'m': {'protocol': protocol, 'url': f'{server.base}/{path}', 'timeout': 5}})
    tool = McpSearchTool(catalog)
    root = str(tmp_path)
    result = _run(tool, session, {'root': root, 'id': 'm', 'keywords': 'ECHO plain'})
    assert not result.is_error
    entry = result.structured_content['results'][0]
    assert entry['id'] == 'm' and entry['keywords'] == 'ECHO plain'
    assert entry['functions'] == [{'name': 'm/echo', 'docstring': 'Echo the arguments back.'},
                                  {'name': 'm/plain', 'docstring': 'Return plain text.'}]
    repeat = _run(tool, session, {'root': root, 'id': 'm', 'keywords': 'echo'})
    assert repeat.structured_content['results'][0]['functions'] == []
    everything = _run(tool, session, {'root': root, 'id': 'm'})
    assert [f['name'] for f in everything.structured_content['results']
            [0]['functions']] == ['m/big', 'm/fail', 'm/jsontext', 'm/secret']

def test_search_applies_allow_and_deny(tmp_path: Path, server: FakeServer, catalog: McpCatalog):
    _write_config(
        tmp_path, {
            'allowed': _http(
                server, allow=[
                    'echo', 'plain']), 'denied': _http(
                        server, deny=['secret'])})
    tool = McpSearchTool(catalog)
    root = str(tmp_path)
    result = _run(tool, Session(id='s'), {'root': root, 'id': 'allowed'}, {'root': root, 'id': 'denied'})
    allowed, denied = (r['functions'] for r in result.structured_content['results'])
    assert [f['name'] for f in allowed] == ['allowed/echo', 'allowed/plain']
    assert 'denied/secret' not in [f['name'] for f in denied] and len(denied) == 5

def test_search_reports_item_errors_and_keeps_other_items(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    _write_config(tmp_path, {'m': _http(server)})
    result = _run(
        McpSearchTool(catalog), session, {
            'root': str(tmp_path), 'id': 'nope'}, {
                'root': str(tmp_path), 'id': 'm', 'keywords': 'plain'})
    assert 'Unknown MCP ID' in result.structured_content['errors'][0]['error']
    assert result.structured_content['errors'][0]['id'] == 'nope'
    assert len(result.structured_content['results']) == 1

def test_search_without_commands_file_is_item_error(tmp_path: Path, catalog: McpCatalog, session: Session):
    result = _run(McpSearchTool(catalog), session, {'root': str(tmp_path), 'id': 'm'})
    assert 'not found' in result.structured_content['errors'][0]['error']
'# --- mcp_usage -----------------------------------------------------------------------------------'

def test_usage_returns_input_schema_once(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    _write_config(tmp_path, {'m': _http(server, deny=['secret'])})
    tool = McpUsageTool(catalog)
    root = str(tmp_path)
    result = _run(tool, session, {'root': root, 'name': 'm/echo'})
    entry = result.structured_content['results'][0]
    assert entry['name'] == 'm/echo'
    assert entry['input_schema'] == TOOLS_PAGE_1[0]['inputSchema']
    assert entry['description'].startswith('Echo the arguments back.')
    repeat = _run(tool, session, {'root': root, 'name': 'm/echo'})
    assert 'already returned' in repeat.structured_content['errors'][0]['error']

@pytest.mark.parametrize('name, message', [('m/secret', 'No function'), ('m/missing', 'No function'), ('other/echo', 'Unknown MCP ID'), ('echo', 'must have the form')])
def test_usage_rejects_unavailable_functions(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session, name: str, message: str):
    _write_config(tmp_path, {'m': _http(server, deny=['secret'])})
    result = _run(McpUsageTool(catalog), session, {'root': str(tmp_path), 'name': name})
    assert message in result.structured_content['errors'][0]['error']
    assert not result.structured_content.get('results')
'# --- mcp_call ------------------------------------------------------------------------------------'

def _call_item(root: Path, function: str, **arguments: Any) -> dict[str, Any]:
    return {'root': str(root), 'id': function, 'arguments': arguments}

@pytest.mark.parametrize('protocol', ['http', 'sse'])
def test_call_returns_structured_text_and_json_text(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session, protocol: str):
    path = 'mcp' if protocol == 'http' else 'sse'
    _write_config(tmp_path, {'m': {'protocol': protocol, 'url': f'{server.base}/{path}', 'timeout': 5}})
    result = _run(
        McpCallTool(catalog),
        session,
        _call_item(
            tmp_path,
            'm/echo',
            text='hi'),
        _call_item(
            tmp_path,
            'm/plain'),
        _call_item(
            tmp_path,
            'm/jsontext'))
    results = result.structured_content['results']
    assert [r['id'] for r in results] == ['m/echo', 'm/plain', 'm/jsontext']
    assert results[0]['result'] == {'echo': {'text': 'hi'}}
    assert results[1]['result'] == 'hello'
    assert results[2]['result'] == {'nested': {'values': [1, 2, 3]}}
    assert not result.structured_content.get('errors')

def test_call_without_arguments_uses_empty_object(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    _write_config(tmp_path, {'m': _http(server)})
    result = _run(McpCallTool(catalog), session, {'root': str(tmp_path), 'id': 'm/echo'})
    assert result.structured_content['results'][0]['result'] == {'echo': {}}

def test_call_isolates_item_errors(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    _write_config(tmp_path, {'m': _http(server, deny=['secret'])})
    result = _run(
        McpCallTool(catalog),
        session,
        _call_item(
            tmp_path,
            'm/fail'),
        _call_item(
            tmp_path,
            'm/secret'),
        _call_item(
            tmp_path,
            'x/echo'),
        _call_item(
            tmp_path,
            'nofunction'),
        _call_item(
            tmp_path,
            'm/plain'))
    errors = {e['id']: e['error'] for e in result.structured_content['errors']}
    assert errors['m/fail'] == 'boom'
    assert 'not available' in errors['m/secret']
    assert 'Unknown MCP ID' in errors['x/echo']
    assert 'must have the form' in errors['nofunction']
    assert [r['result'] for r in result.structured_content['results']] == ['hello']

def test_call_rejects_non_object_arguments(tmp_path: Path, catalog: McpCatalog, session: Session):
    item = {'root': str(tmp_path), 'id': 'm/echo', 'arguments': ['x']}
    result = _run(McpCallTool(catalog), session, item)
    assert result.is_error and 'JSON object' in result.content[0]['text']

def test_call_spills_oversized_result_to_disk(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    _write_config(tmp_path, {'m': _http(server)})
    result = _run(McpCallTool(catalog), session, _call_item(tmp_path, 'm/big'), _call_item(tmp_path, 'm/plain'))
    big, small = result.structured_content['results']
    assert 'result' not in big and small['result'] == 'hello'
    path = Path(big['result_file'])
    try:
        assert path.suffix == '.json'
        assert json.loads(path.read_text(encoding='utf-8')) == BIG_DOCUMENT
        assert big['result_file_stats']
        warnings = ' '.join(big['warnings'])
        assert str(path) in warnings and str(MAX_INLINE_CHARS) in warnings
    finally:
        path.unlink(missing_ok=True)

def test_call_returns_oversized_result_inline_when_spill_disabled(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    _write_config(tmp_path, {'m': _http(server)}, spill_to_disk=False)
    result = _run(McpCallTool(catalog), session, _call_item(tmp_path, 'm/big'))
    assert result.structured_content['results'][0]['result'] == BIG_DOCUMENT
    assert not result.warnings

def test_call_returns_oversized_result_inline_when_spill_disabled_for_request(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    _write_config(tmp_path, {'m': _http(server)})
    context = ToolContext(session=session, arguments={'items': [_call_item(tmp_path, 'm/big')]}, spill_disabled=True)
    result = McpCallTool(catalog).handle(context)
    assert result.structured_content['results'][0]['result'] == BIG_DOCUMENT
    assert not result.warnings

def test_call_per_mcp_spill_setting_overrides_default(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    _write_config(tmp_path, {'m': _http(server, spill_to_disk=False)}, spill_to_disk=True)
    result = _run(McpCallTool(catalog), session, _call_item(tmp_path, 'm/big'))
    assert result.structured_content['results'][0]['result'] == BIG_DOCUMENT
'# --- cache and lazy initialisation ----------------------------------------------------------------'

def test_listing_is_cached_until_commands_file_changes(tmp_path: Path, server: FakeServer, catalog: McpCatalog):
    config = _write_config(tmp_path, {'m': _http(server, deny=['echo'])})
    tool = McpSearchTool(catalog)
    root = str(tmp_path)

    def names(session_id: str) -> list[str]:
        result = _run(tool, Session(id=session_id), {'root': root, 'id': 'm'})
        return [f['name'] for f in result.structured_content['results'][0]['functions']]
    assert 'm/echo' not in names('one')
    assert server.methods.count('tools/list') == 2
    assert 'm/echo' not in names('two')
    assert server.methods.count('tools/list') == 2
    _write_config(tmp_path, {'m': _http(server)})
    stamp = config.stat().st_mtime_ns + 5000000000
    os.utime(config, ns=(stamp, stamp))
    assert 'm/echo' in names('three')
    assert server.methods.count('tools/list') == 4

def test_tools_connect_lazily(tmp_path: Path, server: FakeServer, registry: ToolRegistry, session: Session):
    _write_config(tmp_path, {'m': _http(server)})
    assert all((registry.get(name) is not None for name in ('mcp_search', 'mcp_usage', 'mcp_call')))
    assert server.methods == []
    tool = registry.get('mcp_search')
    result = tool.handler(ToolContext(session=session, arguments={'items': [{'root': str(tmp_path), 'id': 'm'}]}))
    assert result.structured_content['results'][0]['functions']
    assert server.methods[0] == 'initialize'
'# --- OpenAPI -------------------------------------------------------------------------------------'
OPENAPI = "\nopenapi: 3.0.0\npaths:\n  /pets/{id}:\n    parameters:\n      - name: id\n        in: path\n        required: true\n        schema: {type: integer}\n    get:\n      operationId: getPet\n      summary: Get a pet\n      description: Returns one pet.\n      parameters:\n        - name: verbose\n          in: query\n          description: Include details.\n          schema: {type: boolean}\n        - name: X-Token\n          in: header\n          required: true\n          schema: {type: string}\n    delete:\n      operationId: deletePet\n  /pets:\n    post:\n      operationId: createPet\n      requestBody:\n        required: true\n        content:\n          application/json:\n            schema:\n              $ref: '#/components/schemas/Pet'\n  /text:\n    get:\n      summary: Plain text\ncomponents:\n  schemas:\n    Pet:\n      type: object\n      required: [name]\n      properties:\n        name: {type: string}\n        parent: {$ref: '#/components/schemas/Pet'}\n"

@pytest.fixture
def openapi_root(tmp_path: Path, server: FakeServer) -> Path:
    pytest.importorskip('yaml')
    schema = tmp_path / 'api.yaml'
    schema.write_text(OPENAPI, encoding='utf-8')
    _write_config(tmp_path,
                  {'api': {'protocol': 'openapi',
                           'schema': str(schema),
                           'host': f'{server.base}/v1/',
                           'headers': {'Authorization': 'Bearer t'},
                           'deny': ['deletePet']}})
    return tmp_path

def test_openapi_search_and_usage_derive_schema(openapi_root: Path, catalog: McpCatalog, session: Session):
    search = _run(McpSearchTool(catalog), session, {'root': str(openapi_root), 'id': 'api'})
    assert [f['name'] for f in search.structured_content['results'][0]
            ['functions']] == ['api/createPet', 'api/getPet', 'api/get_text']
    usage = _run(McpUsageTool(catalog), session, {'root': str(
        openapi_root), 'name': 'api/getPet'}, {'root': str(openapi_root), 'name': 'api/createPet'})
    get_pet, create_pet = usage.structured_content['results']
    assert get_pet['description'] == 'Get a pet\n\nReturns one pet.'
    schema = get_pet['input_schema']
    assert schema['required'] == ['id', 'X-Token']
    assert schema['properties']['id'] == {'type': 'integer'}
    assert schema['properties']['verbose'] == {'type': 'boolean', 'description': 'Include details.'}
    body = create_pet['input_schema']['properties']['body']
    assert body['required'] == ['name']
    assert 'Recursive reference' in body['properties']['parent']['description']

def test_openapi_call_maps_arguments_to_request(openapi_root: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    root = str(openapi_root)
    result = _run(McpCallTool(catalog),
                  session,
                  {'root': root,
                   'id': 'api/getPet',
                   'arguments': {'id': 7,
                                 'verbose': True,
                                 'X-Token': 'abc'}},
                  {'root': root,
                   'id': 'api/createPet',
                   'arguments': {'body': {'name': 'Rex'}}},
                  {'root': root,
                   'id': 'api/get_text'})
    got, created, text = result.structured_content['results']
    assert got['result'] == {'id': '7', 'verbose': ['true'], 'token': 'abc', 'auth': 'Bearer t'}
    assert created['result'] == {'created': {'name': 'Rex'}}
    assert text['result'] == 'plain text'

def test_openapi_call_errors(openapi_root: Path, catalog: McpCatalog, session: Session):
    root = str(openapi_root)
    result = _run(McpCallTool(catalog),
                  session,
                  {'root': root,
                   'id': 'api/deletePet',
                   'arguments': {'id': 1}},
                  {'root': root,
                   'id': 'api/getPet',
                   'arguments': {'id': 1}},
                  {'root': root,
                   'id': 'api/getPet',
                   'arguments': {'id': 1,
                                 'X-Token': 'a',
                                 'bogus': 1}},
                  {'root': root,
                   'id': 'api/createPet',
                   'arguments': {}},
                  {'root': root,
                   'id': 'api/get_text',
                   'arguments': {}})
    errors = [e['error'] for e in result.structured_content['errors']]
    assert 'not available' in errors[0]
    assert "Missing required argument 'X-Token'" in errors[1]
    assert 'Unknown argument' in errors[2] and 'bogus' in errors[2]
    assert "Missing required argument 'body'" in errors[3]
    assert len(result.structured_content['results']) == 1

def test_openapi_http_error_status_is_item_error(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    pytest.importorskip('yaml')
    schema = tmp_path / 'api.yaml'
    schema.write_text('paths:\n  /missing:\n    get:\n      operationId: missing\n', encoding='utf-8')
    _write_config(tmp_path, {'api': {'protocol': 'openapi', 'schema': str(schema), 'host': f'{server.base}/v1'}})
    result = _run(McpCallTool(catalog), session, {'root': str(tmp_path), 'id': 'api/missing'})
    assert 'HTTP 404' in result.structured_content['errors'][0]['error']

def test_openapi_delete_without_body_returns_status(tmp_path: Path, server: FakeServer, catalog: McpCatalog, session: Session):
    pytest.importorskip('yaml')
    schema = tmp_path / 'api.yaml'
    schema.write_text(OPENAPI, encoding='utf-8')
    _write_config(tmp_path, {'api': {'protocol': 'openapi', 'schema': str(schema), 'host': f'{server.base}/v1'}})
    result = _run(McpCallTool(catalog), session, {'root': str(tmp_path), 'id': 'api/deletePet', 'arguments': {'id': 3}})
    assert result.structured_content['results'][0]['result'] == {'status': 204}