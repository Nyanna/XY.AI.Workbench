"""``tool_call`` – restricted Python context with on-demand tool injection.

(:mod:`xy.ai.mcpc.tools.ast.script`), but general-purpose: instead of a
file's AST, the sandbox is handed the functions/methods named by ``tool_ids``
(looked up in the ``FunctionRegistry`` instance the tool was registered
with). The namespace persists per session across calls, so a script can stash
objects (including large outputs, see :data:`STREAM_SPILL_THRESHOLD`) for
later reuse.
"""
import contextlib
import io
from xy.ai.mcpc.tools._tool_helpers import resolve_script_source
from dataclasses import dataclass, field
from typing import Any
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult, text_content
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.function_registry import FunctionRegistry
from xy.ai.mcpc.tools.results import SinglePayload
from xy.ai.mcpc.tools.tool_registry import ToolFeature
from threading import RLock
__all__ = [
    'ToolCallError',
    'ToolCallExecution',
    'fresh_namespace',
    'inject_tools',
    'run_tool_call',
    'ToolCallTool',
    'register']
_NAMESPACE_STATE_KEY = 'tool_call_namespace'
STREAM_SPILL_THRESHOLD = 4000
_EXECUTION_LOCK = RLock()
_SAFE_BUILTINS = {
    name: getattr(
        __builtins__,
        name,
        None) if not isinstance(
            __builtins__,
            dict) else __builtins__.get(name) for name in (
                'print',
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
                'repr',
                'abs',
                'round',
                'Exception',
                'ValueError',
                'TypeError',
                'KeyError',
                'IndexError',
                'StopIteration',
        'RuntimeError')}

class ToolCallError(Exception):
    """Raised when *tool_ids* cannot be resolved/injected."""

@dataclass(frozen=True)
class ToolCallExecution:
    stdout: str
    stderr: str
    error: str | None = None

def fresh_namespace() -> dict[str, Any]:
    return {'__builtins__': _SAFE_BUILTINS}

def _sanitize_identifier(tool_id: str) -> str:
    chars = [c if c.isalnum() or c == '_' else '_' for c in tool_id]
    ident = ''.join(chars)
    if not ident or ident[0].isdigit():
        ident = f'_{ident}'
    return ident

def inject_tools(functions: FunctionRegistry, namespace: dict[str, Any], tool_ids: list[str]) -> dict[str, str]:
    """Bind every id in *tool_ids* into *namespace* under a valid identifier.

    Args:
        functions: Registry to resolve *tool_ids* against.
        namespace: Persistent exec namespace to mutate.
        tool_ids: Ids of functions registered in *functions*.

    Returns:
        Mapping of the variable name each tool was bound to, to its id.

    Raises:
        ToolCallError: If any id in *tool_ids* is not registered.
    """
    bound: dict[str, str] = {}
    for tool_id in tool_ids:
        entry = functions.get(tool_id)
        if entry is None:
            raise ToolCallError(f'No function registered under id: {tool_id}')
        var_name = _sanitize_identifier(tool_id)
        namespace[var_name] = entry.func
        bound[var_name] = tool_id
    return bound

def _spill(namespace: dict[str, Any], text: str, label: str) -> str:
    """Store *text* under a fresh variable name in *namespace*; return that name."""
    counter = namespace.get('_tool_call_spill_counter', 0) + 1
    namespace['_tool_call_spill_counter'] = counter
    var_name = f'_{label}_spill_{counter}'
    namespace[var_name] = text
    return var_name

def run_tool_call(namespace: dict[str, Any], code: str) -> ToolCallExecution:
    """Execute *code* against the persistent *namespace*, capturing STDOUT/STDERR.

    *namespace* is used as both globals and locals, so assignments made by
    *code* persist in it for later calls. Only ``print``/error output is
    captured; ``code`` may hold arbitrary objects in *namespace* for reuse.

    Args:
        namespace: Persistent exec namespace (see :func:`fresh_namespace`).
        code: Python source to execute; imports are not available (restricted
            builtins only, see ``_SAFE_BUILTINS``).

    Returns:
        ToolCallExecution: Captured STDOUT/STDERR and, if execution failed, an
        error message (STDOUT/STDERR captured up to the point of failure).
    """
    stdout_buf, stderr_buf = (io.StringIO(), io.StringIO())
    error: str | None = None
    try:
        with _EXECUTION_LOCK, contextlib.redirect_stdout(stdout_buf), contextlib.redirect_stderr(stderr_buf):
            '# noqa: S102'
            exec(compile(code, '<tool-call>', 'exec'), namespace)
    except SyntaxError as exc:
        error = f'Script syntax error: {exc.msg}'
    except Exception as exc:
        '# noqa: BLE001'
        error = f'Script failed: {type(exc).__name__}: {exc}'
    return ToolCallExecution(stdout=stdout_buf.getvalue(), stderr=stderr_buf.getvalue(), error=error)

@dataclass(frozen=True, kw_only=True)
class ToolCallOutput(SinglePayload):
    """Captured output of a script; spilled streams are referenced by variable name.

    ``exception`` is the script's own failure, not a failure of the tool call.
    """
    stdout: str | None = None
    stderr: str | None = None
    stdout_var: str | None = None
    stderr_var: str | None = None
    exception: str | None = None

class ToolCallTool(ToolDefinition):
    name = 'tool_call'
    '# Generic executor of every registered function, hence all features are reachable through it.'
    features = frozenset({ToolFeature.INPUT_LINENO, ToolFeature.INPUT_ASTID, ToolFeature.PROVIDES_OUTLINE})
    title = 'Run a script against injected tools'
    description = 'Run Python code against a restricted, session-persistent context. Only text sent to print() is returned to the context — variable assignments alone (e.g. `r = tool(...)`) are persisted only. Complex objects are not auto-formatted: inspect their structure (e.g. via the type sources shown by tool_usage) and explicitly iterate/print the fields you need (e.g. `for x in r.results: print(x["title"])`).'
    input_schema = {
        'type': 'object',
        'properties': {
            'tool_ids': {
                'type': 'array',
                'items': {
                    'type': 'string'},
                'description': "Ids of functions to inject into 'code' as same-named variables."},
            'code': {
                'type': 'string',
                        'description': 'Python script, or an absolute/relative path to a script file (only if the value is nothing but a path to an existing file); restricted builtins, no imports. Must explicitly print() any result you want to see — assignments are session-persistent. iterate/extract fields yourself before printing.'}},
        'required': [
            'tool_ids',
            'code']}

    def __init__(self, functions: FunctionRegistry) -> None:
        self._functions = functions

    def handle(self, ctx: ToolContext) -> ToolResult:
        """# The namespace persists across calls, and stream redirection is process-wide."""
        with _EXECUTION_LOCK:
            return self._execute(ctx)

    def _execute(self, ctx: ToolContext) -> ToolResult:
        args: dict[str, Any] = ctx.arguments
        namespace: dict[str, Any] = ctx.session.state.setdefault(_NAMESPACE_STATE_KEY, fresh_namespace())
        try:
            inject_tools(self._functions, namespace, list(args.get('tool_ids', [])))
        except ToolCallError as exc:
            return ToolResult.failure(str(exc))
        try:
            code = resolve_script_source(args['code'])
        except (OSError, UnicodeDecodeError) as exc:
            return ToolResult.failure(f'Failed to read script file: {exc}')
        execution = run_tool_call(namespace, code)
        fields: dict[str, str] = {}
        warnings: list[str] = []
        if len(execution.stdout) > STREAM_SPILL_THRESHOLD:
            var_name = _spill(namespace, execution.stdout, 'stdout')
            fields['stdout_var'] = var_name
            warnings.append(f"STDOUT exceeded {STREAM_SPILL_THRESHOLD} characters and was stored as '{var_name}' in the persistent context. Filter it (e.g. slicing, splitlines(), grep-like logic) and print only what's needed via a follow-up tool_call using '{var_name}'.")
        else:
            fields['stdout'] = execution.stdout
        if execution.stderr:
            if len(execution.stderr) > STREAM_SPILL_THRESHOLD:
                var_name = _spill(namespace, execution.stderr, 'stderr')
                fields['stderr_var'] = var_name
                warnings.append(
                    f"STDERR exceeded {STREAM_SPILL_THRESHOLD} characters and was stored as '{var_name}' in the persistent context. Filter it and re-print via a follow-up tool_call using '{var_name}'.")
            else:
                fields['stderr'] = execution.stderr
        return ToolResult.ok(ToolCallOutput(exception=execution.error, warnings=tuple(warnings), **fields))

def register(registry: ToolRegistry, functions: FunctionRegistry) -> None:
    registry.register(ToolCallTool(functions))