"""``mcp_usage`` – description and input schema of MCP functions, for a batch of items."""
from dataclasses import dataclass
from threading import Lock
from typing import Any
from xy.ai.mcpc.tools._tool_helpers import batch_schema, handle_batch_tool
from xy.ai.mcpc.tools.mcp_hub import McpCatalog, McpHubError, default_catalog, split_function_id
from xy.ai.mcpc.tools.mcp_hub.backends import RemoteTool
from xy.ai.mcpc.tools.results import BatchResult, ItemError, ItemResult
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult
__all__ = ['McpUsageItem', 'describe_mcp_function', 'McpUsageTool', 'register']
_SEEN_STATE_KEY = 'mcp_usage_seen'
_SEEN_LOCK = Lock()

@dataclass(frozen=True)
class McpUsageItem:
    """One function to describe.

    Attributes:
        root: Absolute path to the project root containing ``commands.json``.
        name: Function name ``<MCP ID>/<Function ID>``.
    """
    root: str
    name: str

    def key(self) -> dict[str, Any]:
        return {'root': self.root, 'name': self.name}

def describe_mcp_function(catalog: McpCatalog, root: str, full_id: str) -> RemoteTool:
    """Look up the description and input schema of ``<MCP ID>/<Function ID>``.

    Raises:
        McpHubError: If the MCP or function is unknown or not permitted.
    """
    mcp_id, function_id = split_function_id(full_id)
    tool = catalog.tools(root, mcp_id).get(function_id)
    if tool is None:
        raise McpHubError(f"No function '{function_id}' available in MCP '{mcp_id}'.")
    return tool

@dataclass(frozen=True)
class McpUsageResult(ItemResult):
    """Input description of one function, mirroring its input for result association."""
    item: McpUsageItem
    description: str
    input_schema: dict[str, Any]

    def key(self) -> dict[str, Any]:
        return self.item.key()

    def payload(self) -> dict[str, Any]:
        return {'description': self.description, 'input_schema': self.input_schema}

@dataclass(frozen=True)
class McpUsageError(ItemError):
    """A function whose usage could not be returned, mirroring its input for result association."""
    item: McpUsageItem

    def key(self) -> dict[str, Any]:
        return self.item.key()

class McpUsageBatchResult(BatchResult[McpUsageResult, McpUsageError]):
    """Input descriptions per requested function."""

def _describe_one(catalog: McpCatalog, ctx: ToolContext, item: McpUsageItem) -> McpUsageResult:
    tool = describe_mcp_function(catalog, item.root, item.name)
    with _SEEN_LOCK:
        seen: set[str] = ctx.session.state.setdefault(_SEEN_STATE_KEY, set())
        key = f'{item.root}|{item.name}'
        if key in seen:
            raise McpHubError(
                f"Usage for '{
                    item.name}' was already returned earlier in this session; refer to that earlier result.")
        seen.add(key)
    return McpUsageResult(item=item, description=tool.description, input_schema=tool.input_schema)

class McpUsageTool(ToolDefinition):
    name = 'mcp_usage'
    title = 'Show MCP function usage'
    description = 'Get the description and input schema of MCP functions for a batch of items, as served by the MCP itself or derived from its OpenAPI schema.'
    _ITEM_PROPERTIES = {
        'root': {
            'type': 'string',
            'description': 'Absolute path to the project root containing commands.json.'},
        'name': {
            'type': 'string',
            'description': "Function name '<MCP ID>/<Function ID>', as returned by mcp_search."}}
    _ITEM_REQUIRED = ['root', 'name']
    input_schema = batch_schema(_ITEM_PROPERTIES, _ITEM_REQUIRED, 'Functions to describe.')

    def __init__(self, catalog: McpCatalog | None=None) -> None:
        self._catalog = catalog

    def handle(self, ctx: ToolContext) -> ToolResult:
        catalog = self._catalog or default_catalog()

        def item_factory(it: dict[str, Any]) -> McpUsageItem:
            return McpUsageItem(root=it['root'], name=it['name'])

        def run(items: list[McpUsageItem]) -> McpUsageBatchResult:
            results: list[McpUsageResult] = []
            errors: list[McpUsageError] = []
            for item in items:
                try:
                    results.append(_describe_one(catalog, ctx, item))
                except McpHubError as exc:
                    errors.append(McpUsageError(item=item, error=str(exc)))
            return McpUsageBatchResult(results=results, errors=errors)
        return handle_batch_tool(ctx, item_factory, run, McpHubError)

def register(registry: ToolRegistry) -> None:
    registry.register(McpUsageTool())