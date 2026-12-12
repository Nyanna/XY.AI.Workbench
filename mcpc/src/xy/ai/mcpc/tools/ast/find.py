"""``ast_find`` tool: find AST nodes by type, name, id, line range or parent type."""
from __future__ import annotations
import re
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.ast import core
from xy.ai.mcpc.tools.ast.common import SELECTOR_PROPS
from xy.ai.mcpc.tools.function_registry import FunctionRegistry
from xy.ai.mcpc.tools._tool_helpers import require_items
from xy.ai.mcpc.tools.results import BatchResult, ItemError, ItemResult
from xy.ai.mcpc.tools.tool_registry import ToolFeature
from xy.ai.mcpc.tools.ast.base import AstFileNotFound
__all__ = ['AST_FIND_DESCRIPTION', 'FileNodesResult', 'FindNodesResult', 'ast_find', 'FindNodesTool', 'register']

@dataclass(frozen=True)
class FileNodesResult:
    """Nodes matching the given selectors within a single file.

    Attributes:
        path: The path exactly as given in the input.
        nodes: Outline-style node descriptions (see :class:`core.OutlineNode`)
            matching the given selectors, suited for retrieval and navigation.
    """
    path: str
    nodes: list[core.OutlineNode]

@dataclass(frozen=True)
class FindNodesResult:
    """Result of :func:`ast_find`.

    Attributes:
        files: One :class:`FileNodesResult` per successfully searched path, in order.
        errors: One :class:`FindItemError` per failed path, in order.
    """
    files: list[FileNodesResult]
    errors: list[FindItemError] = field(default_factory=list)

def _load_tolerant(path: str) -> core.Tree:
    """Try a unique filename with the given stem when the path is missing."""
    try:
        return core.load(path)[1]
    except AstFileNotFound:
        parent = Path(path).parent
        stem = Path(path).name
        if parent.is_dir():
            matches = [p for p in parent.iterdir() if p.is_file() and p.stem == stem]
            if len(matches) == 1:
                return core.load(str(matches[0]))[1]
        raise
_MAX_FIND_NODE_CHARS = 15000

def _checked_file_result(path: str, nodes: list[core.OutlineNode]) -> FileNodesResult:
    """Reject oversized node source before converting the result to MCP output."""
    pending = list(nodes)
    while pending:
        node = pending.pop()
        size = len(node.code) if node.code is not None else 0
        if size > _MAX_FIND_NODE_CHARS:
            detail = f'Node {node.id!r} has {size} source characters.'
            limit = f'ast_find allows at most {_MAX_FIND_NODE_CHARS} per node.'
            hint = 'Narrow the request to a smaller AST node or use search with a file filter, a specific pattern, and a low match limit.'
            raise core.AstError(f'{detail} {limit} {hint}')
        pending.extend(node.children)
    return FileNodesResult(path=path, nodes=nodes)

def _find_in_file(path: str, *, exact: dict[str, Any], lineno: int | None, end_lineno: int | None, no_selector: bool, pattern: re.Pattern[str] | None, with_lines: bool, with_type: bool) -> FileNodesResult:
    tree = _load_tolerant(path)
    if no_selector:
        nodes = core.build_outline(core.locate_all(tree), with_code=True, with_lines=with_lines, with_type=with_type)
        return _checked_file_result(path, nodes)
    candidates = core.find(tree, **exact)
    if not candidates and exact.get('id') and (not any((v for k, v in exact.items() if k != 'id'))):
        fallback = core.resolve_by_prefix(core.locate_all(tree), exact['id'])
        candidates = [fallback] if fallback is not None else []
    if not candidates and lineno is None and (end_lineno is None) and (pattern is None):
        word = exact.get('node_type')
        if word and len(word) >= 3 and re.fullmatch('\\w+', word):
            rest = {k: v for k, v in exact.items() if k != 'node_type'}
            pool = core.find(tree, **rest) if any(rest.values()) else core.locate_all(tree)
            word_pattern = re.compile(f'\\b{re.escape(word)}\\b', re.IGNORECASE)
            hits: list[core.Located] = []
            hit_ids: set[str] = set()
            for m in word_pattern.finditer(tree.source):
                first = tree.source.count('\n', 0, m.start()) + 1
                last = tree.source.count('\n', 0, max(m.end() - 1, m.start())) + 1
                loc = core.most_specific(pool, first, last)
                if loc is not None and loc.node_id not in hit_ids:
                    hit_ids.add(loc.node_id)
                    hits.append(loc)
            nodes = core.build_outline(hits, with_code=True, with_lines=with_lines, with_type=True)
            return _checked_file_result(path, nodes)
    if lineno is not None or end_lineno is not None:
        start = lineno if lineno is not None else end_lineno
        end = end_lineno if end_lineno is not None else lineno
        hit = core.most_specific(candidates, start, end)
        if hit is not None:
            candidates = [hit]
        else:
            overlap = [c for c in candidates if c.lineno <= end and c.end_lineno >= start]
            candidates = [
                c for c in overlap if not any(
                    (o is not c and c.lineno <= o.lineno and (
                        o.end_lineno <= c.end_lineno) for o in overlap))]
    if pattern is None:
        nodes = core.build_outline(candidates, with_code=True, with_lines=with_lines, with_type=with_type)
        return _checked_file_result(path, nodes)
    source = tree.source
    seen: set[str] = set()
    ordered: list[core.Located] = []
    for m in pattern.finditer(source):
        start_line = source.count('\n', 0, m.start()) + 1
        end_line = source.count('\n', 0, max(m.end() - 1, m.start())) + 1
        loc = core.most_specific(candidates, start_line, end_line)
        if loc is not None and loc.node_id not in seen:
            seen.add(loc.node_id)
            ordered.append(loc)
    nodes = core.build_outline(ordered, with_code=True, with_lines=with_lines, with_type=with_type)
    return _checked_file_result(path, nodes)

def ast_find(paths: list[str], *, id: str | None=None, name: str | None=None, node_type: str | None=None, lineno: int | None=None, end_lineno: int | None=None, parent_type: str | None=None, text: str | None=None, regexp: str | None=None, with_lines: bool=True) -> FindNodesResult:
    """Find nodes by id, type, name, line range, parent type, text or regexp.

    ``ast_find`` is the single retrieval point that restricts on node properties;
    every other tool addresses nodes purely by ``id``. ``text``/``regexp`` are
    matched against each file's whole source, and each match is attributed to the
    most specific (smallest) enclosing node rather than to every ancestor whose
    source happens to contain it. Matches are returned with their full source. If a node's source exceeds
    15,000 characters, the file is reported as an error instead.
    Called with no selector at all, ``ast_find`` returns the whole node tree per
    file, nested like ``ast_outline`` but including source.

    Args:
        paths: Absolute paths of the files to search. Must be non-empty.
        id: Engine-independent unique node id (primarily name-based path).
        name: Exact simple name a node's ``name`` must equal.
        node_type: Regular expression (case-insensitive, ``re.search``) a
            node's type name must match. If a file yields no match and the
            value is a single word of at least 3 characters (e.g. ``Use``,
            ``import``), a second pass searches the file for that whole word
            (case-insensitive) and returns the most specific enclosing nodes.
        lineno: Line the target node must contain; selects the most specific
            (smallest) matching node. Combined with ``end_lineno``, selects the
            most specific node fully covering ``[lineno, end_lineno]``; if none
            does, all innermost nodes overlapping the range are returned.
        end_lineno: End line of the target range; see ``lineno``. May be given
            alone to select the most specific node containing that single line.
        parent_type: Node type name of the enclosing container (case-insensitive).
        text: Case-insensitive substring to search for in each file.
        regexp: Regular expression to search for in each file (``re.finditer``).
        with_lines: Whether to populate each match's line range.

    Returns:
        FindNodesResult: Results and errors per file, each in input order. Any
        number of matches per file (including zero) is a normal, successful result.

    Raises:
        core.AstError: If ``paths`` is empty or a regular expression is invalid.
    """
    if not paths:
        raise core.AstError("'paths' must be a non-empty list.")
    if node_type is not None:
        try:
            re.compile(node_type)
        except re.error as exc:
            raise core.AstError(f'Invalid regexp: {exc}') from exc
    exact = dict(id=id, name=name, node_type=node_type, parent_type=parent_type)
    structural = dict(exact, lineno=lineno, end_lineno=end_lineno)
    no_selector = not any(structural.values()) and text is None and (regexp is None)
    pattern: re.Pattern[str] | None = None
    if not no_selector and (text is not None or regexp is not None):
        if regexp is not None:
            try:
                pattern = re.compile(regexp)
            except re.error as exc:
                raise core.AstError(f'Invalid regexp: {exc}') from exc
        else:
            pattern = re.compile(re.escape(text), re.IGNORECASE)
    with_type = node_type is not None
    files: list[FileNodesResult] = []
    errors: list[FindItemError] = []
    for path in paths:
        try:
            files.append(
                _find_in_file(
                    path,
                    exact=exact,
                    lineno=lineno,
                    end_lineno=end_lineno,
                    no_selector=no_selector,
                    pattern=pattern,
                    with_lines=with_lines,
                    with_type=with_type))
        except (core.AstError, OSError, UnicodeDecodeError) as exc:
            errors.append(FindItemError(path=path, error=str(exc)))
    return FindNodesResult(files=files, errors=errors)

@dataclass(frozen=True)
class FileNodes(ItemResult):
    """Wire form of :class:`FileNodesResult`."""
    path: str
    nodes: list[dict[str, Any]]

    def key(self) -> dict[str, Any]:
        return {'path': self.path}

    def payload(self) -> dict[str, Any]:
        return {'nodes': self.nodes or 'no match'}

@dataclass(frozen=True)
class FindItemError(ItemError):
    path: str

    def key(self) -> dict[str, Any]:
        return {'path': self.path}

class FindBatchResult(BatchResult[FileNodes, FindItemError]):
    """One result or error per input path."""
AST_FIND_DESCRIPTION = 'Filter the AST-node tree of a list of files by type, name, id, line range, parent type, text substring or regexp (grep). Returns matches per file with their full source and reports file failures separately. Use this when looking up content within known files, without IDs, or when retrieving the whole node for a term.'

class FindNodesTool(ToolDefinition):
    name = 'ast_find'
    title = 'Find code, text, id, and content within the specified files.'
    description = AST_FIND_DESCRIPTION
    input_schema = {
        'type': 'object',
        'properties': {
            'paths': {
                'type': 'array',
                'items': {
                    'type': 'string'},
                'description': 'Absolute paths of the files to search (never directories).'},
            **SELECTOR_PROPS,
            'text': {
                'type': 'string',
                        'description': 'Case-insensitive substring that the node’s source must contain. Example: `import` finds nodes containing imports.'},
            'regexp': {
                'type': 'string',
                'description': 'Regular expression that the node’s source must match (`re.search` semantics).'}},
        'required': ['paths']}

    def handle(self, ctx: ToolContext) -> ToolResult:
        """Delegate to :func:`ast_find`, translating the MCP schema to/from the AST API."""
        args: dict[str, Any] = ctx.arguments
        paths, error = require_items(ctx, key='paths')
        if error is not None:
            return error
        with_lines = ctx.has_feature(ToolFeature.INPUT_LINENO)
        try:
            result = ast_find(
                paths=paths,
                id=args.get('id'),
                name=args.get('name'),
                node_type=args.get('node_type'),
                lineno=args.get('lineno'),
                end_lineno=args.get('end_lineno'),
                parent_type=args.get('parent_type'),
                text=args.get('text'),
                regexp=args.get('regexp'),
                with_lines=with_lines)
        except core.AstError as exc:
            return ToolResult.failure(str(exc))
        return ToolResult.ok(
            FindBatchResult(
                results=[
                    FileNodes(
                        path=f.path,
                        nodes=[
                            core.to_dict(n) for n in f.nodes]) for f in result.files],
                errors=result.errors))

def register(registry: ToolRegistry, functions: FunctionRegistry) -> None:
    registry.register(FindNodesTool())
    functions.register(ast_find)