"""``mcp_search`` – keyword listing of the functions of configured MCPs, for a batch of items."""
from dataclasses import dataclass
from threading import Lock
from typing import Any
from xy.ai.mcpc.tools._tool_helpers import batch_schema, handle_batch_tool
from xy.ai.mcpc.tools.mcp_hub import McpCatalog, McpHubError, default_catalog
from xy.ai.mcpc.tools.mcp_hub.backends import RemoteTool
from xy.ai.mcpc.tools.results import BatchResult, ItemError, ItemResult
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult
__all__ = ['McpSearchItem', 'search_mcp_tools', 'McpSearchTool', 'register']
_SEEN_STATE_KEY = 'mcp_search_seen'
_SEEN_LOCK = Lock()

@dataclass(frozen=True)
class McpSearchItem:
    """One search.

    Attributes:
        root: Absolute path to the project root containing ``commands.json``.
        id: MCP ID defined in the ``mcps`` section.
        keywords: Space-separated keywords; blank lists all functions.
    """
    root: str
    id: str
    keywords: str | None = None

    def key(self) -> dict[str, Any]:
        key = {'root': self.root, 'id': self.id}
        if self.keywords:
            key['keywords'] = self.keywords
        return key

def _first_doc_line(doc: str) -> str:
    for line in doc.splitlines():
        stripped = line.strip()
        if stripped:
            return stripped
    return ''

def search_mcp_tools(tools: dict[str, RemoteTool], keywords: str) -> list[RemoteTool]:
    """Functions whose name or description contains any keyword; all functions if *keywords* is blank.

    Returns:
        Matches sorted alphabetically by name.
    """
    words = [w.lower() for w in keywords.split() if w]
    matches = [tool for tool in tools.values() if not words or any(
        (w in tool.name.lower() or w in tool.description.lower() for w in words))]
    matches.sort(key=lambda t: t.name)
    return matches

@dataclass(frozen=True)
class McpSearchResult(ItemResult):
    """Functions of one MCP matching a search, mirroring its input for result association."""
    item: McpSearchItem
    functions: list[dict[str, str]]

    def key(self) -> dict[str, Any]:
        return self.item.key()

    def payload(self) -> dict[str, Any]:
        return {'functions': self.functions}

@dataclass(frozen=True)
class McpSearchError(ItemError):
    """A search that failed, mirroring its input for result association."""
    item: McpSearchItem

    def key(self) -> dict[str, Any]:
        return self.item.key()

class McpSearchBatchResult(BatchResult[McpSearchResult, McpSearchError]):
    """Functions matching the keywords, per search item."""

def _search_one(catalog: McpCatalog, ctx: ToolContext, item: McpSearchItem) -> McpSearchResult:
    candidates = search_mcp_tools(catalog.tools(item.root, item.id), item.keywords or '')
    with _SEEN_LOCK:
        seen: set[str] = ctx.session.state.setdefault(_SEEN_STATE_KEY, set())
        matches = [t for t in candidates if f'{item.root}|{item.id}/{t.name}' not in seen]
        seen.update((f'{item.root}|{item.id}/{t.name}' for t in matches))
    functions = [{'name': f'{item.id}/{t.name}', 'docstring': _first_doc_line(t.description)} for t in matches]
    return McpSearchResult(item=item, functions=functions)

class McpSearchTool(ToolDefinition):
    name = 'mcp_search'
    title = 'Search MCP functions'
    description = "List the functions of MCPs configured in a project root's commands.json for a batch of items, optionally filtered by space-separated English keywords matched against name and description. Function names are '<MCP ID>/<Function ID>'; a function already returned earlier in this session is not returned again."
    _ITEM_PROPERTIES = {
        'root': {
            'type': 'string', 'description': 'Absolute path to the project root containing commands.json.'}, 'id': {
                'type': 'string', 'description': 'MCP ID defined in the mcps section of commands.json.'}, 'keywords': {
                    'type': 'string', 'description': 'Space-separated English keywords; omit to list all functions.'}}
    _ITEM_REQUIRED = ['root', 'id']
    input_schema = batch_schema(_ITEM_PROPERTIES, _ITEM_REQUIRED, 'Searches.')

    def __init__(self, catalog: McpCatalog | None=None) -> None:
        self._catalog = catalog

    def handle(self, ctx: ToolContext) -> ToolResult:
        catalog = self._catalog or default_catalog()

        def item_factory(it: dict[str, Any]) -> McpSearchItem:
            return McpSearchItem(root=it['root'], id=it['id'], keywords=it.get('keywords'))

        def run(items: list[McpSearchItem]) -> McpSearchBatchResult:
            results: list[McpSearchResult] = []
            errors: list[McpSearchError] = []
            for item in items:
                try:
                    results.append(_search_one(catalog, ctx, item))
                except McpHubError as exc:
                    errors.append(McpSearchError(item=item, error=str(exc)))
            return McpSearchBatchResult(results=results, errors=errors)
        return handle_batch_tool(ctx, item_factory, run, McpHubError)

def register(registry: ToolRegistry) -> None:
    registry.register(McpSearchTool())