"""Batch lexical and semantic project search via the local xyrag server."""
from dataclasses import dataclass
from http.client import HTTPException
from pathlib import Path
from typing import Any
from xy.ai.mcpc.tools._tool_helpers import batch_schema, format_match_line, handle_batch_tool
from xy.ai.mcpc.tools.function_registry import FunctionRegistry
from xy.ai.mcpc.tools.rag._process import RagProcess
from xy.ai.mcpc.tools.results import BatchResult, ItemError, ItemResult
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools._mcpcignore import is_allowed
from xy.ai.mcpc.tools.ast import core
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolFeature, ToolRegistry, ToolResult
__all__ = ['RagError', 'RagItem', 'RagResult', 'RagItemError', 'RagBatchResult', 'rag', 'register_rag_tool']
_PROCESS = RagProcess()

class RagError(Exception):
    """A RAG search could not be completed."""

@dataclass(frozen=True)
class RagItem:
    root: str
    query: str | None = None
    semantic_query: str | None = None
    include: list[str] | None = None
    exclude: list[str] | None = None
    max_results: int | None = None
    precision: int | None = None
    diagnostics: bool = False

@dataclass(frozen=True)
class RagResult(ItemResult):
    item: RagItem
    results: list[dict[str, Any]]
    layers: list[dict[str, Any]] | None = None

    def key(self) -> dict[str, Any]:
        return {'root': self.item.root}

    def payload(self) -> dict[str, Any]:
        payload = {'results': self.results}
        if self.layers is not None:
            payload['layers'] = self.layers
        return payload

@dataclass(frozen=True)
class RagItemError(ItemError):
    item: RagItem

    def key(self) -> dict[str, Any]:
        return {'root': self.item.root}

    def payload(self) -> dict[str, Any]:
        return {}

class RagBatchResult(BatchResult[RagResult, RagItemError]):
    pass

def _request_fields(item: RagItem) -> dict[str, Any]:
    if item.query is None and item.semantic_query is None:
        raise RagError("Provide 'query', 'semantic_query', or both.")
    fields: dict[str, Any] = {}
    for label, key, text in (('query', 'query', item.query), ('semantic_query', 'semanticQuery', item.semantic_query)):
        if text is not None:
            if not isinstance(text, str) or not text.strip():
                raise RagError(f'{label!r} must be a non-empty string.')
            fields[key] = text
    if item.max_results is not None and (type(item.max_results) is not int or item.max_results < 1):
        raise RagError("'max_results' must be a positive integer.")
    if item.precision is not None and (type(item.precision) is not int or not 0 <= item.precision <= 255):
        raise RagError("'precision' must be an integer between 0 and 255.")
    root = Path(item.root)
    if not root.is_absolute() or not root.is_dir():
        raise RagError("'root' must be the absolute path of an existing project directory.")
    request: dict[str, Any] = {'root': str(root.resolve()), 'json': fields}
    for key, value in (('include', item.include), ('exclude', item.exclude), ('maxResults', item.max_results), ('precision', item.precision)):
        if value is not None:
            request[key] = value
    return request

def _visible_result_path(root: Path, value: Any, extra_rules: list[str] | tuple[str, ...] | None=None) -> bool:
    if not isinstance(value, str) or not value:
        return False
    relative = Path(value)
    if relative.is_absolute() or '..' in relative.parts:
        return False
    path = root / relative
    try:
        resolved = path.resolve()
    except (OSError, RuntimeError, ValueError):
        return False
    return resolved.is_relative_to(root) and is_allowed(
        path, extra_rules) and (
            resolved == path or is_allowed(
                resolved, extra_rules))

def _visible_results(root: Path, results: list[Any], extra_rules: list[str] | tuple[str, ...] | None=None) -> list[dict[str, Any]]:
    visible = []
    for result in results:
        if not isinstance(result, dict):
            continue
        paths = [result[key] for key in ('File', 'Directory') if key in result]
        if not paths or not all((_visible_result_path(root, path, extra_rules) for path in paths)):
            continue
        '# Comma-joined child names are ambiguous and may include hidden paths.'
        entry = {
            key: value for key,
            value in result.items() if key not in (
                'Files',
                'Subdirectories',
                'fileCount',
                'directoryCount',
                'ResidentScore')}
        lines = entry.get('Lines')
        if isinstance(lines, dict):
            entry['Lines'] = {key: format_match_line(text)[0] if isinstance(
                text, str) else text for key, text in lines.items()}
        visible.append(entry)
    return visible

def _group_match_lines(root: Path, result: dict[str, Any], *, with_lines: bool) -> dict[str, Any]:
    file = result.get('File')
    lines = result.get('Lines')
    if not isinstance(file, str) or not isinstance(lines, dict) or (not lines):
        return result
    try:
        located = core.locate_all(core.load(str(root / file))[1])
    except (core.AstError, OSError, RuntimeError, HTTPException, ValueError):
        return result
    by_node: dict[str, list[Any]] = {}
    unresolved: dict[str, Any] = {}
    for key, text in lines.items():
        try:
            lineno = int(key)
        except (TypeError, ValueError):
            lineno = 0
        node = core.most_specific(located, lineno, lineno) if lineno > 0 else None
        if node is None or not isinstance(text, str):
            unresolved[key] = text
        else:
            match = {'lineno': lineno, 'match': text} if with_lines else text
            by_node.setdefault(node.node_id, []).append(match)
    if not by_node:
        return result
    grouped = {**result, 'nodes': [{'id': node_id, 'matches': matches} for node_id, matches in by_node.items()]}
    if unresolved:
        grouped['Lines'] = unresolved
    else:
        del grouped['Lines']
    return grouped

def _search_one(item: RagItem, *, with_nodes: bool, with_lines: bool, extra_rules: list[str] | tuple[str, ...] | None=None) -> RagResult:
    from xy.ai.mcpc.tools.rag.openapi.QueryClientImpl import QueryClientImpl
    from xy.ai.mcpc.tools.rag.openapi.request.query.post.json.QueryRequest import QueryRequest
    try:
        request_fields = _request_fields(item)
        request = QueryRequest(request_fields)
    except (OSError, RuntimeError, ValueError, TypeError) as exc:
        raise RagError(f'Invalid RAG request: {exc}') from exc
    try:
        client = QueryClientImpl(_PROCESS.base_url())
    except (OSError, RuntimeError) as exc:
        raise RagError(f'Could not start xyrag: {exc}') from exc
    try:
        response = client.runQuery(request)
    except (OSError, HTTPException, ValueError) as exc:
        raise RagError(f'xyrag request failed: {exc}') from exc
    if response.status_code != '200':
        error_response = response.get_code_400() or response.get_code_500()
        error = error_response.get_Json() if error_response is not None else None
        message = error.get_Message() if error is not None and isinstance(error.node, dict) else None
        status = f'xyrag returned HTTP {response.status_code}'
        raise RagError(f'{status}: {message}' if message else status)
    body = response.get_code_200().get_Json()
    if body is None or not isinstance(body.node, dict):
        raise RagError('xyrag returned an invalid response body.')
    results = body.node.get('results')
    layers = body.node.get('layers')
    if not isinstance(results, list) or not isinstance(layers, list):
        raise RagError('xyrag response is missing search results or layer status.')
    warnings = []
    for layer in layers:
        if not isinstance(layer, dict):
            raise RagError('xyrag returned an invalid layer status.')
        layer_id = layer.get('layer_id', 'RAG layer')
        detail = layer.get('detail')
        error = detail.get('error') if isinstance(detail, dict) else None
        if error:
            warnings.append(f'{layer_id}: {error}')
        elif layer.get('aborted'):
            warnings.append(f'{layer_id} stopped before completing the search.')
    root = Path(request_fields['root'])
    visible = _visible_results(root, results, extra_rules)
    if with_nodes:
        visible = [_group_match_lines(root, result, with_lines=with_lines) for result in visible]
    return RagResult(item=item, results=visible, layers=layers if item.diagnostics else None, warnings=tuple(warnings))

def rag(items: list[RagItem], *, with_nodes: bool=False, with_lines: bool=False, extra_rules: list[str] | tuple[str, ...] | None=None) -> RagBatchResult:
    """Search projects lexically, semantically, or both. Limits apply per layer and item.

    Set ``with_nodes`` to group match lines by AST node ID and ``with_lines`` to
    include line numbers in those groups. Set ``diagnostics`` on an item to
    include its layer statistics.
    """
    if not items:
        raise RagError("'items' must be a non-empty list.")
    results: list[RagResult] = []
    errors: list[RagItemError] = []
    for item in items:
        try:
            results.append(_search_one(item, with_nodes=with_nodes, with_lines=with_lines, extra_rules=extra_rules))
        except RagError as exc:
            errors.append(RagItemError(item=item, error=str(exc)))
    return RagBatchResult(results=results, errors=errors)

class RagTool(ToolDefinition):
    name = 'rag'
    title = 'Search a project lexically or semantically'
    description = 'Run one or more independent searches within project directories. Use query for lexical search or semantic_query for natural-language search. Narrow the search with include/exclude globs.'
    input_schema = batch_schema(
        {
            'root': {
                'type': 'string',
                'description': 'Absolute path of the project root.'},
            'query': {
                'type': 'string',
                'description': 'Lexical search query. Supply this or semantic_query, or both.'},
            'semantic_query': {
                'type': 'string',
                        'description': 'Natural-language query for semantic search.'},
            'include': {
                'type': 'array',
                'items': {
                    'type': 'string'},
                'description': 'Project-relative include globs. A non-empty list takes precedence over exclude.'},
            'exclude': {
                'type': 'array',
                'items': {
                    'type': 'string'},
                'description': 'Project-relative exclude globs, used only when include is empty or omitted.'},
            'max_results': {
                'type': 'integer',
                'minimum': 1,
                'description': 'Maximum results per search layer.'},
            'precision': {
                'type': 'integer',
                'minimum': 0,
                'maximum': 255,
                'description': 'Precision preference from 0 (fastest) to 255 (most precise).'},
            'diagnostics': {
                'type': 'boolean',
                'default': False,
                'description': 'Include search layer statistics in the result.'}},
        ['root'],
        'Independent RAG searches to run.')

    def handle(self, ctx: ToolContext) -> ToolResult:

        def run(items: list[RagItem]) -> RagBatchResult:
            return rag(
                items, with_nodes=ctx.has_feature(
                    ToolFeature.INPUT_ASTID), with_lines=ctx.has_feature(
                        ToolFeature.INPUT_LINENO), extra_rules=ctx.session.extra_allow)
        return handle_batch_tool(ctx, lambda item: RagItem(**item), run, RagError)

def register_rag_tool(registry: ToolRegistry, functions: FunctionRegistry) -> None:
    registry.register(RagTool())
    functions.register(rag)