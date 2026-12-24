"""``mcp_call`` – execute MCP functions in parallel batches; oversized results spill over to disk."""
import os
import tempfile
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from typing import Any
from xy.ai.mcpc.server.json_codec import JsonCodec
from xy.ai.mcpc.tools._tool_helpers import batch_schema, handle_batch_tool
from xy.ai.mcpc.tools.mcp_hub import McpCatalog, McpHubError, default_catalog
from xy.ai.mcpc.tools.process import _spill_extra_info
from xy.ai.mcpc.tools.results import BatchResult, ItemError, ItemResult
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult
__all__ = ['MAX_INLINE_CHARS', 'McpCallItem', 'McpCallTool', 'register']
MAX_INLINE_CHARS = 3000
_MAX_WORKERS = 8

@dataclass(frozen=True)
class McpCallItem:
    """One function call.

    Attributes:
        root: Absolute path to the project root containing ``commands.json``.
        id: Function ``<MCP ID>/<Function ID>``.
        arguments: Input object of the function.
    """
    root: str
    id: str
    arguments: dict[str, Any] = field(default_factory=dict)

    def key(self) -> dict[str, Any]:
        return {'root': self.root, 'id': self.id}

@dataclass(frozen=True)
class McpCallResult(ItemResult):
    """Outcome of one call: the result inline, or the file it was saved to with stats and outline."""
    item: McpCallItem
    result: Any = None
    result_file: str | None = None
    result_file_stats: dict[str, Any] | None = None
    result_file_outline: list[dict[str, Any]] | None = None

    def key(self) -> dict[str, Any]:
        return self.item.key()

    def payload(self) -> dict[str, Any]:
        if self.result_file is None:
            return {'result': self.result}
        payload: dict[str, Any] = {'result_file': self.result_file, 'result_file_stats': self.result_file_stats}
        if self.result_file_outline is not None:
            payload['result_file_outline'] = self.result_file_outline
        return payload

@dataclass(frozen=True)
class McpCallError(ItemError):
    """A call that failed, mirroring its input for result association."""
    item: McpCallItem

    def key(self) -> dict[str, Any]:
        return self.item.key()

class McpCallBatchResult(BatchResult[McpCallResult, McpCallError]):
    """Outcomes of the calls of a batch."""

def _write_result(result: Any) -> str:
    """Write *result* to a fresh temp file (``.json`` for structured data) and return its path."""
    is_text = isinstance(result, str)
    text = result if is_text else JsonCodec.encode(result, indent=2)
    fd, path = tempfile.mkstemp(prefix='mcpc-mcp-call-', suffix='.txt' if is_text else '.json')
    try:
        with os.fdopen(fd, 'w', encoding='utf-8') as fh:
            fh.write(text)
    except BaseException:
        os.close(fd)
        raise
    return path

def _size(result: Any) -> int:
    return len(result) if isinstance(result, str) else len(JsonCodec.encode(result, compact=True))

def _call_one(catalog: McpCatalog, ctx: ToolContext, item: McpCallItem) -> McpCallResult:
    result, spec = catalog.call(item.root, item.id, item.arguments)
    if ctx.spill_disabled or not spec.spill_to_disk or _size(result) <= MAX_INLINE_CHARS:
        return McpCallResult(item=item, result=result)
    try:
        path = _write_result(result)
    except OSError as exc:
        raise McpHubError(f'Failed to save the result to disk: {exc}') from exc
    stats, outline, notes = _spill_extra_info(path, ctx)
    warnings = (
        f'Result limit of {MAX_INLINE_CHARS} characters exceeded, saved to `{path}`. Reduce the resulting token amount: filter it with targeted commands (grep, head, tail, ast_outline).',
        *
        notes)
    return McpCallResult(
        item=item,
        result_file=path,
        result_file_stats=stats,
        result_file_outline=outline,
        warnings=warnings)

def _call_safe(catalog: McpCatalog, ctx: ToolContext, item: McpCallItem) -> McpCallResult | McpCallError:
    try:
        return _call_one(catalog, ctx, item)
    except McpHubError as exc:
        return McpCallError(item=item, error=str(exc))

class McpCallTool(ToolDefinition):
    name = 'mcp_call'
    title = 'Call MCP functions'
    description = f"Call functions of MCPs configured in a project root's commands.json for a batch of items. Items run in parallel, so use separate calls for dependent steps. Pass each input as a JSON object matching the schema from mcp_usage. Results up to {MAX_INLINE_CHARS} characters are returned inline; larger ones are saved to a file, returned with its stats and outline, so filter them with targeted follow-up reads."
    _ITEM_PROPERTIES = {
        'root': {
            'type': 'string',
            'description': 'Absolute path to the project root containing commands.json.'},
        'id': {
            'type': 'string',
            'description': "Function '<MCP ID>/<Function ID>', as returned by mcp_search."},
        'arguments': {
            'type': 'object',
            'description': 'Input of the function as defined by mcp_usage.'}}
    _ITEM_REQUIRED = ['root', 'id']
    input_schema = batch_schema(_ITEM_PROPERTIES, _ITEM_REQUIRED, 'Function calls, executed in parallel.')

    def __init__(self, catalog: McpCatalog | None=None) -> None:
        self._catalog = catalog

    def handle(self, ctx: ToolContext) -> ToolResult:
        catalog = self._catalog or default_catalog()

        def item_factory(it: dict[str, Any]) -> McpCallItem:
            arguments = it.get('arguments')
            if arguments is None:
                arguments = {}
            if not isinstance(arguments, dict):
                raise TypeError("'arguments' must be a JSON object")
            return McpCallItem(root=it['root'], id=it['id'], arguments=arguments)

        def run(items: list[McpCallItem]) -> McpCallBatchResult:
            with ThreadPoolExecutor(max_workers=min(_MAX_WORKERS, len(items))) as pool:
                outcomes = list(pool.map(lambda item: _call_safe(catalog, ctx, item), items))
            return McpCallBatchResult(
                results=[
                    o for o in outcomes if isinstance(
                        o, McpCallResult)], errors=[
                            o for o in outcomes if isinstance(
                                o, McpCallError)])
        return handle_batch_tool(ctx, item_factory, run, McpHubError)

def register(registry: ToolRegistry) -> None:
    registry.register(McpCallTool())