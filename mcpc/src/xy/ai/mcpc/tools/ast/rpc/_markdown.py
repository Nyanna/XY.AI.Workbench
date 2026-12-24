"""Markdown RPC adapter backed by MCPC's Node.js runtime."""
from __future__ import annotations
from xy.ai.mcpc.node_process import _ENGINE_DIR, _MAIN, NodeProcess
from xy.ai.mcpc.tools.ast.rpc._engine import AppendInfoNodesValidateClientImpl, RpcEngine
import os
from collections.abc import Callable
from xy.ai.mcpc.tools.tool_context import AppEnvironment
from threading import Lock
from xy.ai.mcpc.rpc_process import RpcProcess
__all__ = ['MarkdownEngine']

class MarkdownProcess(NodeProcess):

    def default_port(self) -> int:
        return int(os.environ.get('AST_MARKDOWN_PORT', '8789'))
_standalone: NodeProcess | None = None
_standalone_lock = Lock()

def _standalone_process() -> NodeProcess:
    global _standalone
    with _standalone_lock:
        if _standalone is None:
            _standalone = NodeProcess()
        return _standalone

def _environment_process(environment: Callable[[], AppEnvironment | None] | None) -> NodeProcess | None:
    current = environment() if environment is not None else None
    return current.node_process if current is not None else None

class MarkdownEngine(RpcEngine):

    def __init__(self, process: RpcProcess | None=None, *, environment: Callable[[], AppEnvironment | None] | None=None) -> None:
        explicit = process is not None
        super().__init__('markdown', process or _environment_process(environment) or _standalone_process())
        self._environment = None if explicit else environment

    def _rpc(self) -> AppendInfoNodesValidateClientImpl:
        process = _environment_process(self._environment) or self._process
        return AppendInfoNodesValidateClientImpl(process.base_url())