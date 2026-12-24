"""Per-call tool context and the process-wide environment tools run in.
"""
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any, Callable
from xy.ai.mcpc.cli import CliSessionManager
from xy.ai.mcpc.config import ServerConfig
from xy.ai.mcpc.control import ToolControlManager
from xy.ai.mcpc.server.session import SessionStore, Session
from xy.ai.mcpc.tools.function_registry import FunctionRegistry
from dataclasses import field
from threading import Lock
from typing import ClassVar
if TYPE_CHECKING:
    from xy.ai.mcpc.node_process import NodeProcess
    from xy.ai.mcpc.tools.ast.core import AstCache
    from xy.ai.mcpc.tools.agent.profiles import ProfileRegistry
    from xy.ai.mcpc.tools.tool_registry import Tool, ToolFeature, ToolRegistry

@dataclass(slots=True)
class ToolContext:
    """Context handed to a tool handler on invocation."""
    session: 'Session'
    arguments: dict[str, Any]
    registry: 'ToolRegistry | None' = None
    validate_tool_call: 'Callable[[str, dict[str, Any]], Tool] | None' = None
    dispatch_tool_call: 'Callable[[str, dict[str, Any]], dict[str, Any]] | None' = None
    environment: 'AppEnvironment | None' = None
    spill_disabled: bool = False

    def has_feature(self, feature: 'ToolFeature') -> bool:
        """Whether an enabled tool of this session supports *feature* (False without registry)."""
        if self.registry is None:
            return False
        return self.registry.session_has_feature(self.session, feature)

@dataclass(slots=True)
class AppEnvironment:
    """Services and registries belonging to one MCPC server."""
    config: 'ServerConfig'
    registry: 'ToolRegistry'
    functions: 'FunctionRegistry'
    sessions: 'SessionStore'
    cli_manager: 'CliSessionManager'
    profiles: 'ProfileRegistry'
    control_manager: 'ToolControlManager | None' = None
    node_callback_url: str | None = None
    _node_process: 'NodeProcess | None' = field(default=None, init=False, repr=False, compare=False)
    _node_lock: Lock = field(default_factory=Lock, init=False, repr=False, compare=False)
    _active: ClassVar[list['AppEnvironment']] = []
    _ast_cache: 'ClassVar[AstCache | None]' = None
    _shared_lock: ClassVar[Lock] = Lock()

    @staticmethod
    def current() -> 'AppEnvironment | None':
        with AppEnvironment._shared_lock:
            return AppEnvironment._active[-1] if AppEnvironment._active else None

    @staticmethod
    def ast_cache() -> 'AstCache':
        from xy.ai.mcpc.tools.ast.core import AstCache
        with AppEnvironment._shared_lock:
            if AppEnvironment._ast_cache is None:
                AppEnvironment._ast_cache = AstCache()
            return AppEnvironment._ast_cache

    def activate(self) -> None:
        with self._shared_lock:
            if not any((environment is self for environment in self._active)):
                self._active.append(self)

    def deactivate(self) -> None:
        with self._shared_lock:
            self._active[:] = [environment for environment in self._active if environment is not self]

    @property
    def node_process(self) -> 'NodeProcess | None':
        from xy.ai.mcpc.node_process import NodeProcess
        with self._node_lock:
            if self._node_process is None and self.node_callback_url is not None:
                self._node_process = NodeProcess(self.node_callback_url)
            return self._node_process

    def close_node_process(self) -> None:
        with self._node_lock:
            process, self._node_process = (self._node_process, None)
            self.node_callback_url = None
        if process is not None:
            process.close()