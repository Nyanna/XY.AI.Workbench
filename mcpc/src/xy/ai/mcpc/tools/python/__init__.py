"""Python tool – executes a Python script given as content or as a path to a script file."""
import sys
from xy.ai.mcpc.tools._tool_helpers import resolve_script_source
from typing import Any
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult, text_content
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.process import LaunchError, ProcessResult, pack_process_result, run_process
from xy.ai.mcpc.tools.function_registry import FunctionRegistry
from xy.ai.mcpc.tools.results import ItemPayload
__all__ = ['PythonError', 'python', 'PythonTool', 'register_python_tool']
_MAX_STREAM_CHARS = 3000

class PythonError(Exception):
    """Raised when a Python script cannot be executed."""

def python(script: str) -> ProcessResult:
    """Feed ``script`` to a fresh Python interpreter on standard input.
    
    Args:
        script: Python script content to execute, or an absolute/relative path
            to a script file (used if the value is only a path to an existing file).
    
    Returns:
        The exit code and full captured stdout and stderr. Only the MCP tool
        response spills oversized streams to disk.

    Raises:
        PythonError: If Python binary cannot be launched.
    """
    try:
        script = resolve_script_source(script)
    except (OSError, UnicodeDecodeError) as exc:
        raise PythonError(f'Failed to read script file: {exc}') from exc
    try:
        return run_process([sys.executable, '-'], stdin=script)
    except LaunchError as exc:
        raise PythonError(f'Failed to launch Python: {exc}') from exc

class PythonTool(ToolDefinition):
    name = 'python'
    title = 'Run Python script'
    description = 'Execute a Python script passed as content or as a file path. Returns the exit code, standard output and, if present, standard error output.'
    input_schema = {
        'type': 'object',
        'properties': {
            'script': {
                'type': 'string',
                'description': 'Python script content to execute, or an absolute or relative path to a script file (only if the value consists of nothing but a path to an existing file).'}},
        'required': ['script']}

    def handle(self, ctx: ToolContext) -> ToolResult:
        """Delegate to :func:`python` and pack the result into the MCP output schema."""
        args: dict[str, Any] = ctx.arguments
        try:
            result = python(args['script'])
        except PythonError as exc:
            return ToolResult.failure(str(exc))
        return ToolResult.ok(ItemPayload(pack_process_result(result, ctx, max_stream_chars=_MAX_STREAM_CHARS)))

def register_python_tool(registry: ToolRegistry, functions: FunctionRegistry) -> None:
    registry.register(PythonTool())
    functions.register(python)