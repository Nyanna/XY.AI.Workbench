"""A minimal outbound MCP client (Streamable HTTP, JSON-RPC 2.0).

MCPC acts as an MCP *client* towards an external server, forwarding a small set
of hard-coded calls.  The connection is established and initialised lazily on
first use.  Server-initiated notifications / SSE streams are not consumed — only
request/response exchanges are performed.  Both ``application/json`` and
``text/event-stream`` responses are understood.
"""
import json
import threading
import urllib.error
import urllib.request
from typing import Any
from xy.ai.mcpc.server.json_codec import JsonCodec
import queue
import urllib.parse
'#: Protocol revision advertised on ``initialize`` (server may negotiate down).'
DEFAULT_PROTOCOL_VERSION = '2025-06-18'
DEFAULT_USER_AGENT = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36'
'#: Protocol revision of the legacy HTTP+SSE transport.'
SSE_PROTOCOL_VERSION = '2024-11-05'

class McpClientError(RuntimeError):
    """Raised for transport, protocol, or remote JSON-RPC errors."""

class McpClient:
    """Talks JSON-RPC over Streamable HTTP to a single external MCP server."""

    def __init__(self, endpoint: str, *, headers: dict[str, str] | None=None, protocol_version: str=DEFAULT_PROTOCOL_VERSION, client_name: str='xy.ai.mcpc', client_version: str='0.1.0', timeout: float=60.0) -> None:
        self.endpoint = endpoint
        self._static_headers = dict(headers or {})
        self.protocol_version = protocol_version
        self.client_name = client_name
        self.client_version = client_version
        self.timeout = timeout
        self._session_id: str | None = None
        self._negotiated_version: str | None = None
        self._initialized = False
        self._id = 0
        self._lock = threading.RLock()

    def ensure_initialized(self) -> None:
        """Connect and run the ``initialize`` handshake once (idempotent)."""
        with self._lock:
            if self._initialized:
                return
            self._initialize()
            self._initialized = True

    def _initialize(self) -> None:
        result = self._result_or_raise(self._send({'jsonrpc': '2.0',
                                                   'id': self._next_id(),
                                                   'method': 'initialize',
                                                   'params': {'protocolVersion': self.protocol_version,
                                                              'capabilities': {},
                                                              'clientInfo': {'name': self.client_name,
                                                                             'version': self.client_version}}},
                                                  expect_response=True))
        self._negotiated_version = result.get('protocolVersion', self.protocol_version)
        '# Complete the handshake; the server never streams notifications back.'
        self._send({'jsonrpc': '2.0', 'method': 'notifications/initialized'}, expect_response=False)

    def call_tool(self, name: str, arguments: dict[str, Any]) -> dict[str, Any]:
        """Invoke ``tools/call`` and return the raw ``CallToolResult``."""
        self.ensure_initialized()
        with self._lock:
            message = self._send({'jsonrpc': '2.0', 'id': self._next_id(), 'method': 'tools/call',
                                 'params': {'name': name, 'arguments': arguments}}, expect_response=True)
        return self._result_or_raise(message)

    def list_tools(self) -> list[dict[str, Any]]:
        """Invoke ``tools/list`` (following pagination cursors) and return the raw tool definitions."""
        self.ensure_initialized()
        tools: list[dict[str, Any]] = []
        cursor: str | None = None
        while True:
            with self._lock:
                message = self._send({'jsonrpc': '2.0', 'id': self._next_id(), 'method': 'tools/list',
                                     'params': {'cursor': cursor} if cursor else {}}, expect_response=True)
            result = self._result_or_raise(message)
            tools.extend((tool for tool in result.get('tools') or [] if isinstance(tool, dict)))
            cursor = result.get('nextCursor')
            if not cursor:
                return tools

    def _next_id(self) -> int:
        self._id += 1
        return self._id

    def _headers(self) -> dict[str, str]:
        headers = {
            'Content-Type': 'application/json',
            'Accept': 'application/json, text/event-stream',
            'Accept-Language': 'en-US,en;q=0.9',
            'User-Agent': DEFAULT_USER_AGENT}
        headers.update(self._static_headers)
        if self._negotiated_version:
            headers['MCP-Protocol-Version'] = self._negotiated_version
        if self._session_id:
            headers['Mcp-Session-Id'] = self._session_id
        return headers

    def _send(self, payload: dict[str, Any], *, expect_response: bool) -> dict[str, Any] | None:
        data = JsonCodec.encode_bytes(payload)
        request = urllib.request.Request(self.endpoint, data=data, method='POST', headers=self._headers())
        try:
            with urllib.request.urlopen(request, timeout=self.timeout) as resp:
                sid = resp.headers.get('Mcp-Session-Id')
                if sid:
                    self._session_id = sid
                body = resp.read()
                content_type = resp.headers.get('Content-Type', '')
        except urllib.error.HTTPError as exc:
            detail = exc.read().decode('utf-8', 'replace')[:500]
            raise McpClientError(f'HTTP {exc.code} from {self.endpoint}: {detail}')
        except (urllib.error.URLError, OSError) as exc:
            raise McpClientError(f'Cannot reach {self.endpoint}: {exc}')
        if not expect_response:
            return None
        return self._parse_body(body, content_type)

    @staticmethod
    def _parse_body(body: bytes, content_type: str) -> dict[str, Any] | None:
        text = body.decode('utf-8', 'replace').strip()
        if not text:
            return None
        if 'text/event-stream' in content_type:
            messages = []
            for line in text.splitlines():
                line = line.strip()
                if line.startswith('data:'):
                    chunk = line[len('data:'):].strip()
                    if chunk and chunk != '[DONE]':
                        parsed = JsonCodec.try_decode(chunk)
                        if parsed is not None:
                            messages.append(parsed)
            for message in messages:
                if isinstance(message, dict) and ('result' in message or 'error' in message):
                    return message
            return messages[-1] if messages else None
        try:
            return JsonCodec.decode(text)
        except json.JSONDecodeError as exc:
            raise McpClientError(f'Malformed response from {content_type or 'server'}: {exc}')

    @staticmethod
    def _result_or_raise(message: dict[str, Any] | None) -> dict[str, Any]:
        if message is None:
            raise McpClientError('Empty response from MCP server')
        error = message.get('error')
        if error:
            raise McpClientError(f'MCP error {error.get('code')}: {error.get('message')}')
        result = message.get('result')
        if not isinstance(result, dict):
            raise McpClientError('MCP response is missing a result object')
        return result

class SseMcpClient(McpClient):
    """Legacy HTTP+SSE transport: one long-lived event stream plus POSTs to the announced endpoint.

    The stream is opened lazily with the ``initialize`` handshake and reopened on
    the next call after it was closed by the server or by an idle timeout.
    """

    def __init__(self, endpoint: str, **kwargs: Any) -> None:
        kwargs.setdefault('protocol_version', SSE_PROTOCOL_VERSION)
        super().__init__(endpoint, **kwargs)
        self._post_url: str | None = None
        self._stream: Any = None
        self._endpoint_ready = threading.Event()
        self._pending: dict[Any, queue.Queue[dict[str, Any] | None]] = {}
        self._pending_lock = threading.Lock()

    def close(self) -> None:
        """Close the event stream; the next call reconnects."""
        stream, self._stream = (self._stream, None)
        if stream is None:
            return
        try:
            stream.close()
        except OSError:
            pass
        self._reset_connection()

    def _initialize(self) -> None:
        self._open_stream()
        super()._initialize()

    def _open_stream(self) -> None:
        self._endpoint_ready.clear()
        self._post_url = None
        headers = self._headers()
        headers['Accept'] = 'text/event-stream'
        request = urllib.request.Request(self.endpoint, method='GET', headers=headers)
        try:
            stream = urllib.request.urlopen(request, timeout=self.timeout)
        except urllib.error.HTTPError as exc:
            detail = exc.read().decode('utf-8', 'replace')[:500]
            raise McpClientError(f'HTTP {exc.code} from {self.endpoint}: {detail}')
        except (urllib.error.URLError, OSError) as exc:
            raise McpClientError(f'Cannot reach {self.endpoint}: {exc}')
        self._stream = stream
        threading.Thread(target=self._read_stream, args=(stream,), daemon=True, name='mcp-sse-reader').start()
        if not self._endpoint_ready.wait(self.timeout) or self._post_url is None:
            self.close()
            raise McpClientError(f'No message endpoint announced by {self.endpoint}')

    def _read_stream(self, stream: Any) -> None:
        event, data = ('message', [])
        try:
            for raw in stream:
                line = raw.decode('utf-8', 'replace').rstrip('\r\n')
                if not line:
                    if data:
                        self._dispatch(event, '\n'.join(data))
                    event, data = ('message', [])
                elif line.startswith('event:'):
                    event = line[len('event:'):].strip()
                elif line.startswith('data:'):
                    data.append(line[len('data:'):].removeprefix(' '))
        except (OSError, ValueError):
            pass
        finally:
            self._on_stream_closed(stream)

    def _dispatch(self, event: str, data: str) -> None:
        if event == 'endpoint':
            self._post_url = urllib.parse.urljoin(self.endpoint, data.strip())
            self._endpoint_ready.set()
            return
        message = JsonCodec.try_decode(data)
        if not isinstance(message, dict) or 'id' not in message:
            return
        with self._pending_lock:
            waiter = self._pending.get(message['id'])
        if waiter is not None:
            waiter.put(message)

    def _on_stream_closed(self, stream: Any) -> None:
        if self._stream is not stream:
            return
        self._stream = None
        self._reset_connection()

    def _reset_connection(self) -> None:
        with self._pending_lock:
            waiters = list(self._pending.values())
        self._initialized = False
        self._post_url = None
        self._session_id = None
        self._endpoint_ready.set()
        for waiter in waiters:
            waiter.put(None)

    def _send(self, payload: dict[str, Any], *, expect_response: bool) -> dict[str, Any] | None:
        if self._post_url is None:
            raise McpClientError(f'Event stream of {self.endpoint} is not connected')
        message_id = payload.get('id')
        waiter: queue.Queue[dict[str, Any] | None] | None = None
        if expect_response:
            waiter = queue.Queue()
            with self._pending_lock:
                self._pending[message_id] = waiter
        try:
            self._post(payload)
            if waiter is None:
                return None
            try:
                message = waiter.get(timeout=self.timeout)
            except queue.Empty:
                raise McpClientError(f'Timed out waiting for response from {self.endpoint}')
        finally:
            if waiter is not None:
                with self._pending_lock:
                    self._pending.pop(message_id, None)
        if message is None:
            raise McpClientError(f'Event stream of {self.endpoint} closed')
        return message

    def _post(self, payload: dict[str, Any]) -> None:
        request = urllib.request.Request(
            self._post_url,
            data=JsonCodec.encode_bytes(payload),
            method='POST',
            headers=self._headers())
        try:
            with urllib.request.urlopen(request, timeout=self.timeout) as resp:
                resp.read()
        except urllib.error.HTTPError as exc:
            detail = exc.read().decode('utf-8', 'replace')[:500]
            raise McpClientError(f'HTTP {exc.code} from {self._post_url}: {detail}')
        except (urllib.error.URLError, OSError) as exc:
            raise McpClientError(f'Cannot reach {self._post_url}: {exc}')