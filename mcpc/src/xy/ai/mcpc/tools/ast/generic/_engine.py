"""Generic tree-sitter back-end for every non-Python language/format.

Grammars come from ``tree_sitter_language_pack`` (~370 languages, compatible
with tree-sitter 0.26+). Unlike the Python engine there is no ``unparse``:
mutations are plain source-text operations - splice a node's byte-range, or
concatenate - followed by a re-parse, matching how these formats are edited
in practice.

Nodes are addressed engine-independently by a single dotted ``id`` over the
*named* child hierarchy, name/hash based (a Markdown heading always collapses
to a 6-char hex hash) or numeric where no name exists. By default every named
child is addressable, exposing the grammar's native structure as-is; a
language whose native tree doesn't match how it's actually edited overrides
:meth:`TreeSitterEngine.locate_all` in its own subclass (see
:mod:`xy.ai.mcpc.tools.ast.generic._markdown` for Markdown's Page/Heading
model) instead of special-casing this base engine.
"""
from __future__ import annotations
from pathlib import Path
from typing import Any, Callable
from tree_sitter_language_pack import get_parser
from xy.ai.mcpc.tools.ast.base import AstError, Engine, Located, Tree, check_no_control_chars, id_segment
__all__ = ['TreeSitterEngine', 'GenericEngine']
"#: Named child types that usually carry a node's identifier/key."
_NAME_TYPES = {
    'identifier',
    'property_identifier',
    'field_identifier',
    'type_identifier',
    'constant',
    'key',
    'string',
    'bare_key',
    'dotted_key',
    'flow_node',
    'plain_scalar',
    'tag'}

class _SynthNode:
    """Minimal tree-sitter-node stand-in for a node an engine subclass rebuilds
    itself (a contiguous run of real children treated as one unit)."""
    __slots__ = ('type', 'named_children', 'start_byte', 'end_byte', 'start_point', 'end_point', '_source')

    def __init__(self, node_type: str, children: list[Any], source: bytes) -> None:
        self.type = node_type
        self.named_children = children
        self.start_byte = children[0].start_byte
        self.end_byte = children[-1].end_byte
        self.start_point = children[0].start_point
        self.end_point = children[-1].end_point
        self._source = source

    @property
    def text(self) -> bytes:
        return self._source[self.start_byte:self.end_byte]

    @staticmethod
    def child_by_field_name(_field: str) -> None:
        return None

class _RootHolder:
    """Fake container so the shared node-walker can start from a plain child list."""
    __slots__ = ('named_children', 'type')

    def __init__(self, children: list[Any]) -> None:
        self.named_children = children
        self.type = None

class TreeSitterEngine(Engine):
    """One tree-sitter grammar exposed through the common :class:`Engine` API.

    Instances are per-language and cached by :func:`get_engine`; each mutation
    edits ``Tree.source`` and re-parses, so :meth:`serialize` just returns that
    text.
    """

    def __init__(self, symbol: str) -> None:
        self.symbol = symbol
        self.name = f'tree-sitter:{symbol}'
        self._parser = None

    def _parse(self, data: bytes):
        if self._parser is None:
            try:
                self._parser = get_parser(self.symbol)
            except Exception as exc:
                '# noqa: BLE001'
                raise AstError(f"Tree-sitter grammar '{self.symbol}' is unavailable.") from exc
        return self._parser.parse(data)

    def parse(self, source: str, path: Path | None=None) -> Tree:
        return Tree(self, self._parse(source.encode('utf-8')), source, path)

    def empty_tree(self, path: Path | None=None) -> Tree:
        return Tree(self, self._parse(b''), '', path)

    def serialize(self, tree: Tree) -> str:
        return tree.source

    def validate(self, source: str) -> str | None:
        root = self._parse(source.encode('utf-8')).root_node
        if not root.has_error:
            return None
        stack = [root]
        while stack:
            node = stack.pop()
            if node.type == 'ERROR' or node.is_missing:
                return f'Parse error near line {node.start_point[0] + 1}.'
            stack.extend(node.children)
        return 'Parse error.'

    def _name(self, node: Any) -> str | None:
        if node.type == 'section':
            for child in node.named_children:
                if child.type.endswith('heading'):
                    return self._clean_heading(child.text)
        for field in ('name', 'key', 'tag'):
            child = node.child_by_field_name(field)
            if child is not None:
                return self._clean(child.text)
        for child in node.named_children:
            if child.type in _NAME_TYPES:
                return self._clean(child.text)
        return None

    @staticmethod
    def _clean_heading(raw: bytes) -> str:
        return raw.decode('utf-8', 'replace').strip().lstrip('#').strip()

    @staticmethod
    def _clean(raw: bytes) -> str:
        return raw.decode('utf-8', 'replace').strip().strip('"\'')

    def locate_all(self, tree: Tree) -> list[Located]:
        return self._locate_from(tree, tree.raw.root_node, lambda child, depth: True)

    def _locate_from(self, tree: Tree, root: Any, addressable: Callable[[Any, int], bool]) -> list[Located]:
        """Shared node-walker: ``root`` and ``addressable`` let subclasses curate a
        different (possibly synthetic, see ``_markdown._RootHolder``) node set."""
        results: list[Located] = []

        def walk(node: Any, path: str, depth: int) -> None:
            used: dict[str, int] = {}
            for index, child in enumerate(node.named_children):
                if not addressable(child, depth):
                    continue
                is_hashed = child.type in ('section', 'page')
                name = self._name(child)
                seg = id_segment(name, index, used, hash_only=is_hashed, content=self.node_code(child))
                nid = f'{path}.{seg}' if path else seg
                addr_children = [c for c in child.named_children if addressable(c, depth + 1)]
                results.append(
                    Located(
                        tree=tree,
                        node=child,
                        parent=node,
                        index=index,
                        node_id=nid,
                        node_type=child.type,
                        name=name,
                        lineno=child.start_point[0] + 1,
                        end_lineno=child.end_point[0] + 1,
                        parent_type=node.type,
                        expandable=bool(addr_children)))
                walk(child, nid, depth + 1)
        walk(root, '', 0)
        return results

    def signature(self, node: Any, limit: int=80) -> str:
        return self.default_signature(node, limit)

    def docstring(self, node: Any) -> str | None:
        return None

    def node_code(self, node: Any) -> str:
        return node.text.decode('utf-8', 'replace')

    def _splice(self, tree: Tree, start: int, end: int, text: str) -> None:
        data = tree.source.encode('utf-8')
        new = data[:start] + text.encode('utf-8') + data[end:]
        tree.source = new.decode('utf-8')
        tree.raw = self._parse(new)

    def replace(self, loc: Located, code: str) -> None:
        check_no_control_chars(code)
        self._splice(loc.tree, loc.node.start_byte, loc.node.end_byte, code)

    def insert(self, loc: Located, code: str, position: str) -> int:
        check_no_control_chars(code)
        if position == 'before':
            self._splice(loc.tree, loc.node.start_byte, loc.node.start_byte, code + '\n')
        else:
            self._splice(loc.tree, loc.node.end_byte, loc.node.end_byte, '\n' + code)
        return 1

    def delete(self, loc: Located) -> None:
        self._splice(loc.tree, loc.node.start_byte, loc.node.end_byte, '')

    def append(self, tree: Tree, code: str) -> int:
        check_no_control_chars(code)
        sep = '' if not tree.source or tree.source.endswith('\n') else '\n'
        self._splice(tree, len(tree.source.encode('utf-8')), len(tree.source.encode('utf-8')), sep + code)
        return 1
_GENERIC_LEAF_LIMIT = 1500
'#: Node-type fragments of definitions/keyed entries that never join a merged run.'
_MERGE_UNIT_HINTS = (
    'function',
    'method',
    'class',
    'struct',
    'enum',
    'interface',
    'module',
    'namespace',
    'trait',
    'impl',
    'union',
    'template',
    'table',
    'pair',
    'property',
    'type_declaration',
    'type_definition')

class _GenericUnit:
    """One collapsed node: a leaf once its own text fits the size budget (or it
    has no named children anyway), else a branch over its own recursively
    collapsed named children."""
    __slots__ = ('type', 'named_children', 'start_byte', 'end_byte', 'start_point', 'end_point', '_node', '_source')

    def __init__(self, node: Any, children: list[Any], source: bytes) -> None:
        self.type = node.type
        self.named_children = children
        self.start_byte = node.start_byte
        self.end_byte = node.end_byte
        self.start_point = node.start_point
        self.end_point = node.end_point
        self._node = node
        self._source = source

    @property
    def text(self) -> bytes:
        return self._source[self.start_byte:self.end_byte]

    def child_by_field_name(self, field: str) -> Any:
        """Delegate to the wrapped native node, so field-based naming keeps working."""
        return self._node.child_by_field_name(field)

    def children_by_field_name(self, field: str) -> list[Any]:
        """Every native child carrying ``field`` (e.g. a repeated ``condition``)."""
        return self._node.children_by_field_name(field)

def _generic_collapse(node: Any, source: bytes) -> _GenericUnit:
    """Collapse ``node`` into a leaf if its full text fits the budget or it has no
    named children, else into a branch over its own recursively collapsed children."""
    sub = node.named_children
    size = len(node.text.decode('utf-8', 'replace'))
    children = [] if size <= _GENERIC_LEAF_LIMIT or not sub else [_generic_collapse(child, source) for child in sub]
    return _GenericUnit(node, children, source)

class GenericEngine(TreeSitterEngine):
    """Fallback for every tree-sitter grammar without a dedicated engine (XML,
    JSON, TOML, Go, Lua, ...): restructures the native tree into leaves
    collapsed to :data:`_GENERIC_LEAF_LIMIT` characters, instead of exposing
    every single grammar node as its own address.

    Flat sibling lists (a shell script's top level is one node per line) would
    still yield one address per statement, so consecutive small leaves are
    merged into unnamed ``statements`` runs (see :meth:`_merge`), split at
    blank lines and at :data:`_GENERIC_LEAF_LIMIT` characters. A file that
    fits the budget altogether, but has several top-level nodes, is a single
    node. Subclasses tune this through :meth:`_is_unit` (nodes that stay
    addressable on their own) and :meth:`_merges_children` (merge below the
    top level as well)."""

    def _is_unit(self, node: Any, parent: Any=None) -> bool:
        """Whether ``node`` keeps its own address instead of joining a run: it
        has collapsed children of its own, or looks like a definition."""
        return bool(node.named_children) or any((hint in node.type for hint in _MERGE_UNIT_HINTS))

    def _merges_children(self, unit: Any) -> bool:
        """Whether the children of the (non-root) ``unit`` are merged as well."""
        return False

    def _merge(self, children: list[Any], source: bytes, parent: Any=None) -> list[Any]:
        """Fold runs of consecutive non-unit siblings into one leaf each."""
        merged: list[Any] = []
        run: list[Any] = []
        length = 0

        def flush() -> None:
            nonlocal run, length
            if len(run) == 1:
                merged.append(run[0])
            elif run:
                group = _SynthNode('statements', run, source)
                group.named_children = []
                merged.append(group)
            run = []
            length = 0
        for child in children:
            if self._is_unit(child, parent):
                flush()
                merged.append(child)
                continue
            piece = child.end_byte - child.start_byte
            blank_line = bool(run) and child.start_point[0] - run[-1].end_point[0] > 1
            if run and (blank_line or length + piece > _GENERIC_LEAF_LIMIT):
                flush()
            run.append(child)
            length += piece
        flush()
        return merged

    def _collapse(self, node: Any, source: bytes) -> Any:
        unit = _generic_collapse(node, source)
        return self._merge_nested(unit, source)

    def _merge_nested(self, unit: Any, source: bytes) -> Any:
        if unit.named_children:
            children = [self._merge_nested(child, source) for child in unit.named_children]
            unit.named_children = self._merge(children, source, unit) if self._merges_children(unit) else children
        return unit

    def locate_all(self, tree: Tree) -> list[Located]:
        source = tree.source.encode('utf-8')
        root_node = tree.raw.root_node
        top = root_node.named_children
        if len(top) > 1 and len(root_node.text.decode('utf-8', 'replace')) <= _GENERIC_LEAF_LIMIT:
            children = [_GenericUnit(root_node, [], source)]
        else:
            children = self._merge([self._collapse(child, source) for child in top], source)
        return self._locate_from(tree, _RootHolder(children), lambda child, depth: True)