"""``ast_script`` – run restricted Python against the parsed AST.

For complex reorganisation/optimisation the model can operate on the tree
directly. The script runs with an empty ``__builtins__`` plus a small, curated
set of safe names; the only capabilities handed in are ``tree`` (a
:class:`ScriptTree` wrapping the parsed file) and the standard-library
``ast`` module. Any change made through ``tree`` is persisted.

``tree`` exposes the same locate/replace/insert/delete/append primitives the
other ``ast_*`` tools use, so scripts work the same way for Python and
tree-sitter files alike. ``tree.raw`` gives direct access to the engine-native
tree (``ast.Module`` for Python, ``tree_sitter.Tree`` otherwise); only the
Python ``ast.Module`` is safely mutable in place – tree-sitter's parse tree is
read-only and must be edited through ``tree``'s methods instead.
"""
import ast
from xy.ai.mcpc.tools._tool_helpers import resolve_script_source
from dataclasses import dataclass
from typing import Any
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult, text_content
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.ast import core
from xy.ai.mcpc.tools.function_registry import FunctionRegistry
from xy.ai.mcpc.tools.results import Done
__all__ = ['ScriptTree', 'ScriptError', 'AstScriptResult', 'ast_script', 'ScriptTool', 'register']
_SAFE_BUILTINS = {
    name: getattr(
        __builtins__,
        name,
        None) if not isinstance(
            __builtins__,
            dict) else __builtins__.get(name) for name in (
                'isinstance',
                'issubclass',
                'getattr',
                'setattr',
                'hasattr',
                'delattr',
                'len',
                'list',
                'dict',
                'set',
                'tuple',
                'str',
                'int',
                'float',
                'bool',
                'enumerate',
                'range',
                'sorted',
                'reversed',
                'zip',
                'map',
                'filter',
                'any',
                'all',
                'min',
                'max',
                'sum',
                'type',
        'repr')}

class ScriptTree:
    """Engine-agnostic ``tree`` handle exposed to sandboxed scripts.

    Wraps a :class:`core.Tree`, exposing the locate/replace/insert/delete/append
    primitives the other ``ast_*`` tools use, so scripts behave identically
    regardless of which engine parsed the file. ``raw`` gives direct access to
    the engine-native tree; only the Python engine's ``ast.Module`` is safely
    mutable in place, the tree-sitter engine's parse tree is read-only and
    must be edited through the methods below.
    """

    def __init__(self, tree: core.Tree) -> None:
        self._tree = tree

    @property
    def raw(self) -> Any:
        return self._tree.raw

    @property
    def source(self) -> str:
        return self._tree.source

    @property
    def path(self) -> Any:
        return self._tree.path

    def find(self, *, id: str | None=None, node_type: str | None=None, name: str | None=None, parent_type: str | None=None) -> list[core.Located]:
        return core.find(self._tree, id=id, node_type=node_type, name=name, parent_type=parent_type)

    def locate_all(self) -> list[core.Located]:
        return core.locate_all(self._tree)

    def node_code(self, loc: core.Located) -> str:
        return core.edit_node_source(loc)

    def replace(self, loc: core.Located, code: str) -> str | None:
        return core.replace_node(loc, code)

    def insert(self, loc: core.Located, code: str, position: str='after') -> int:
        return core.insert_node(loc, code, position)

    def delete(self, loc: core.Located) -> None:
        core.delete_node(loc)

    def append(self, code: str) -> int:
        return core.append_nodes(self._tree, code)

class ScriptError(Exception):
    """Raised when an AST script cannot be run to completion."""

@dataclass(frozen=True)
class AstScriptResult:
    """Result of :func:`ast_script`.

    Attributes:
        result: Always ``"success"``.
        value: ``repr()`` of the script's ``result`` variable, if the script set one;
            otherwise ``None``.
    """
    result: str
    value: str | None = None

def ast_script(path: str, code: str) -> AstScriptResult:
    """Execute ``code`` in a restricted sandbox exposing the file's tree as ``tree``.

    ``code`` runs with an empty ``__builtins__`` plus a small, curated set of safe
    names (see ``_SAFE_BUILTINS``); the only capabilities handed in are ``tree``
    (a :class:`ScriptTree`) and the standard-library ``ast`` module itself. Any
    mutation made through ``tree`` is persisted to ``path`` on success, for any
    file type the AST tools support (Python or tree-sitter).

    Args:
        path: Absolute path to the file whose AST is exposed as ``tree``.
        code: Python script to execute against ``tree``, or an absolute/relative
            path to a script file (used if the value is only a path to an existing
            file). May assign a module-level
            name ``result`` to return an arbitrary value (reported as its ``repr()``).

    Returns:
        AstScriptResult: Success status and, if the script set one, the ``repr()``
        of its ``result`` variable.

    Raises:
        core.AstError: If ``path`` is invalid.
        ScriptError: If ``code`` has a syntax error, or raises during execution.
    """
    file_path = core.require_path(path)
    tree = core.get_cache().get_tree(file_path)
    try:
        code = resolve_script_source(code)
    except (OSError, UnicodeDecodeError) as exc:
        raise ScriptError(f'Failed to read script file: {exc}') from exc
    env: dict[str, Any] = {'tree': ScriptTree(tree), 'ast': ast}
    sandbox_globals = {'__builtins__': _SAFE_BUILTINS}
    try:
        '# noqa: S102'
        exec(compile(code, '<ast-script>', 'exec'), sandbox_globals, env)
    except SyntaxError as exc:
        raise ScriptError(f'Script syntax error: {exc.msg}') from exc
    except Exception as exc:
        '# noqa: BLE001'
        raise ScriptError(f'Script failed: {type(exc).__name__}: {exc}') from exc
    core.get_cache().save(file_path, tree)
    if 'result' in env:
        return AstScriptResult(result='success', value=repr(env['result']))
    return AstScriptResult(result='success')

@dataclass(frozen=True, kw_only=True)
class ScriptDone(Done):
    value: str | None = None

class ScriptTool(ToolDefinition):
    name = 'ast_script'
    title = 'Run AST script'
    description = "Run a restricted Python script against a file's AST when the single-operation ast_* tools (list/find/read/replace/insert/delete) are insufficient for a complex, multi-step, or conditional transform. Sandboxed globals: 'tree' and 'ast'; no imports; assign 'result' to return data; edits made via 'tree' are saved automatically. See the 'code' parameter for the full tree API and node-attribute reference."
    input_schema = {
        'type': 'object',
        'properties': {
            'path': {
                'type': 'string',
                'description': 'Absolute path to the file.'},
            'code': {
                'type': 'string',
                'description': "Python source (or an absolute/relative path to a script file, if the value is nothing but a path to an existing file) executed with 'tree' and 'ast' as only globals; assign 'result' to return a value; no import statements; builtins limited to isinstance/issubclass/getattr/setattr/hasattr/delattr/len/list/dict/set/tuple/str/int/float/bool/enumerate/range/sorted/reversed/zip/map/filter/any/all/min/max/sum/type/repr. tree API: find(id=None, node_type=None, name=None, parent_type=None)->list[Located]; locate_all()->list[Located] (every addressable node, document order); node_code(loc)->str; replace(loc, code)->str|None; insert(loc, code, position='after'|'before')->int; delete(loc)->None; append(code)->int; source->str; path. Located attrs (engine-independent, mirror the id/type/lines/code fields used by ast_outline/ast_find/ast_read/ast_edit_*/ast_replace/ast_insert/ast_delete): node_id (unique dotted name/hash path from root, e.g. 'MyClass.method' — the id used by every ast_* tool); node_type (reported type, e.g. 'FunctionDef'/'pair'); name (simple name or None); lineno/end_lineno (1-based inclusive span, i.e. the 'lines' field elsewhere); parent_type (enclosing node's type, None at top level); expandable (True = pure container of nested defs, i.e. what 'read' descends into instead of inlining code); node/parent (opaque node handles for use only as tree.* arguments, never introspect their internals); index (position among parent's addressable children); tree (owning Tree; use its .source/.path, nothing else). Note: 'signature'/'docstring' shown by list/find/read (one-line header / short doc, only set for definition-like nodes when code is omitted) have no direct Located field; derive via node_code(loc) if needed."}},
        'required': [
            'path',
            'code']}

    def handle(self, ctx: ToolContext) -> ToolResult:
        """Delegate to :func:`ast_script`, translating the MCP schema to/from the Python API."""
        args: dict[str, Any] = ctx.arguments
        try:
            result = ast_script(args['path'], args['code'])
        except (core.AstError, ScriptError) as exc:
            return ToolResult.failure(str(exc))
        return ToolResult.ok(ScriptDone(result=result.result, value=result.value))

def register(registry: ToolRegistry, functions: FunctionRegistry) -> None:
    registry.register(ScriptTool())
    functions.register(ast_script)