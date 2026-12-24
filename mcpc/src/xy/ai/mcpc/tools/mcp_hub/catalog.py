"""Lazy, per-project cache of MCP backends and their tool listings.

The cache of a project root is dropped whenever the modification time of its
``commands.json`` changes.
"""
import threading
from dataclasses import dataclass, field
from typing import Any
from xy.ai.mcpc.tools.bash.run_command import COMMANDS_FILE
from xy.ai.mcpc.tools.mcp_hub.backends import Backend, RemoteTool, create_backend
from xy.ai.mcpc.tools.mcp_hub.config import McpHubError, McpSpec, commands_path, load_mcps
__all__ = ['McpCatalog', 'default_catalog', 'split_function_id']

def split_function_id(full_id: str) -> tuple[str, str]:
    """Split ``<MCP ID>/<Function ID>`` into its parts."""
    mcp_id, separator, function_id = full_id.partition('/')
    if not separator or not mcp_id or (not function_id):
        raise McpHubError(f"'{full_id}' must have the form '<MCP ID>/<Function ID>'.")
    return (mcp_id, function_id)

@dataclass
class _RootState:
    mtime_ns: int
    specs: dict[str, McpSpec]
    backends: dict[str, Backend] = field(default_factory=dict)
    tools: dict[str, dict[str, RemoteTool]] = field(default_factory=dict)
    lock: threading.RLock = field(default_factory=threading.RLock)

    def close(self) -> None:
        for backend in self.backends.values():
            backend.close()

class McpCatalog:
    """Resolves MCP IDs of a project root to listings and calls; connects on first use."""

    def __init__(self) -> None:
        self._roots: dict[str, _RootState] = {}
        self._lock = threading.Lock()

    def close(self) -> None:
        """Drop all cached state and close open connections."""
        with self._lock:
            states = list(self._roots.values())
            self._roots.clear()
        for state in states:
            state.close()

    def _state(self, root: str) -> _RootState:
        path = commands_path(root)
        try:
            mtime_ns = path.stat().st_mtime_ns
        except OSError:
            raise McpHubError(f"'{COMMANDS_FILE}' not found in project root.") from None
        with self._lock:
            state = self._roots.get(root)
            if state is not None and state.mtime_ns == mtime_ns:
                return state
            stale = state
        fresh = _RootState(mtime_ns=mtime_ns, specs=load_mcps(root))
        with self._lock:
            current = self._roots.get(root)
            if current is not None and current.mtime_ns == mtime_ns:
                return current
            self._roots[root] = fresh
        if stale is not None:
            stale.close()
        return fresh

    def spec(self, root: str, mcp_id: str) -> McpSpec:
        specs = self._state(root).specs
        spec = specs.get(mcp_id)
        if spec is None:
            known = ', '.join(sorted(specs)) or 'none'
            raise McpHubError(f"Unknown MCP ID '{mcp_id}' (configured: {known}).")
        return spec

    def tools(self, root: str, mcp_id: str) -> dict[str, RemoteTool]:
        """Permitted functions of *mcp_id* keyed by function ID, listed once per cache lifetime."""
        state = self._state(root)
        spec = self.spec(root, mcp_id)
        with state.lock:
            tools = state.tools.get(mcp_id)
            if tools is None:
                backend = self._backend(state, spec)
                tools = {t.name: t for t in backend.list_tools() if spec.permits(t.name)}
                state.tools[mcp_id] = tools
            return tools

    def call(self, root: str, full_id: str, arguments: dict[str, Any]) -> tuple[Any, McpSpec]:
        """Call ``<MCP ID>/<Function ID>``; returns the result and the MCP's configuration."""
        mcp_id, function_id = split_function_id(full_id)
        spec = self.spec(root, mcp_id)
        if not spec.permits(function_id) or function_id not in self.tools(root, mcp_id):
            raise McpHubError(f"Function '{full_id}' is not available.")
        state = self._state(root)
        with state.lock:
            backend = self._backend(state, spec)
        return (backend.call(function_id, arguments), spec)

    @staticmethod
    def _backend(state: _RootState, spec: McpSpec) -> Backend:
        with state.lock:
            backend = state.backends.get(spec.id)
            if backend is None:
                backend = state.backends[spec.id] = create_backend(spec)
            return backend
_DEFAULT: McpCatalog | None = None
_DEFAULT_LOCK = threading.Lock()

def default_catalog() -> McpCatalog:
    """The process-wide catalog shared by ``mcp_search``, ``mcp_usage`` and ``mcp_call``."""
    global _DEFAULT
    with _DEFAULT_LOCK:
        if _DEFAULT is None:
            _DEFAULT = McpCatalog()
        return _DEFAULT