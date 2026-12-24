"""Markdown RPC adapter backed by MCPC's Node.js runtime."""
from __future__ import annotations
from xy.ai.mcpc.node_process import _ENGINE_DIR, _MAIN, NodeProcess
from xy.ai.mcpc.tools.ast.rpc._engine import AppendInfoNodesValidateClientImpl, RpcEngine
import os
from collections.abc import Callable
from threading import Lock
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

def __getattr__(name: str):
    if name == '_PROCESS':
        return _standalone_process()
    raise AttributeError(name)

class MarkdownEngine(RpcEngine):

    def __init__(self, process: NodeProcess | Callable[[], NodeProcess] | None=None) -> None:
        super().__init__('markdown', process if process is not None else _standalone_process)

    def _rpc(self) -> AppendInfoNodesValidateClientImpl:
        return AppendInfoNodesValidateClientImpl(self._base_url())