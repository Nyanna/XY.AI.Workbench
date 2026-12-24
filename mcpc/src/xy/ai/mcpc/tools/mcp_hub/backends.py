"""Backends serving the tool listing and the calls of one configured MCP."""
import threading
from abc import ABC, abstractmethod
from dataclasses import dataclass
from typing import Any
from xy.ai.mcpc.server.json_codec import JsonCodec
from xy.ai.mcpc.tools.mcp.client import McpClient, McpClientError, SseMcpClient
from xy.ai.mcpc.tools.mcp_hub.config import McpHubError, McpSpec
from xy.ai.mcpc.utils.text_sanitize import sanitize_text, sanitize_value
__all__ = ['RemoteTool', 'Backend', 'McpProtocolBackend', 'create_backend', 'resolve_call_result']

@dataclass(frozen=True)
class RemoteTool:
    """One callable function of an MCP, with the JSON schema of its input."""
    name: str
    description: str
    input_schema: dict[str, Any]

class Backend(ABC):
    """Transport-specific access to one MCP; all network access happens lazily."""

    @abstractmethod
    def list_tools(self) -> list[RemoteTool]:
        ...

    @abstractmethod
    def call(self, name: str, arguments: dict[str, Any]) -> Any:
        """Call function *name*; return deep JSON data or a string."""

    def close(self) -> None:
        return None

def resolve_call_result(name: str, result: dict[str, Any]) -> Any:
    """Resolve a ``CallToolResult`` into structured data or text, or raise."""
    blocks = result.get('content')
    texts = [
        block.get(
            'text',
            '') for block in blocks if isinstance(
                block,
                dict) and block.get('type') == 'text'] if isinstance(
                    blocks,
        list) else []
    text = sanitize_text('\n'.join(texts))
    if result.get('isError', False):
        raise McpHubError(text or f"'{name}' failed")
    structured = result.get('structuredContent')
    if structured is not None:
        return sanitize_value(structured)
    parsed = JsonCodec.try_decode(text)
    if isinstance(parsed, (dict, list)):
        return sanitize_value(parsed)
    return text

class McpProtocolBackend(Backend):
    """An MCP server reached via Streamable HTTP or legacy HTTP+SSE."""

    def __init__(self, spec: McpSpec) -> None:
        self._spec = spec
        self._client: McpClient | None = None
        self._lock = threading.Lock()

    def _get_client(self) -> McpClient:
        with self._lock:
            if self._client is None:
                client_class = SseMcpClient if self._spec.protocol == 'sse' else McpClient
                self._client = client_class(self._spec.url, headers=self._spec.headers, timeout=self._spec.timeout)
            return self._client

    def list_tools(self) -> list[RemoteTool]:
        try:
            raw_tools = self._get_client().list_tools()
        except McpClientError as exc:
            raise McpHubError(str(exc)) from exc
        tools: list[RemoteTool] = []
        for raw in raw_tools:
            name = raw.get('name')
            if not isinstance(name, str) or not name:
                continue
            schema = raw.get('inputSchema')
            tools.append(
                RemoteTool(
                    name=name,
                    description=str(
                        raw.get('description') or raw.get('title') or ''),
                    input_schema=schema if isinstance(
                        schema,
                        dict) else {
                        'type': 'object'}))
        return tools

    def call(self, name: str, arguments: dict[str, Any]) -> Any:
        try:
            result = self._get_client().call_tool(name, arguments)
        except McpClientError as exc:
            raise McpHubError(str(exc)) from exc
        return resolve_call_result(name, result)

    def close(self) -> None:
        client = self._client
        close = getattr(client, 'close', None)
        if callable(close):
            close()

def create_backend(spec: McpSpec) -> Backend:
    if spec.protocol == 'openapi':
        from xy.ai.mcpc.tools.mcp_hub.openapi import OpenApiBackend
        return OpenApiBackend(spec)
    return McpProtocolBackend(spec)