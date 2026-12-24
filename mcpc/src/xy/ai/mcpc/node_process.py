"""The Node.js runtime shared by one MCPC server's Node-backed APIs."""
from __future__ import annotations
import os
import re
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Event, Thread
from xy.ai.mcpc.rpc_process import RpcProcess

def _workspace_root() -> Path:
    for ancestor in Path(__file__).resolve().parents:
        if (ancestor / 'ast-engines').is_dir():
            return ancestor
    raise RuntimeError(f"could not locate an 'ast-engines' directory above {__file__}")
_ENGINE_DIR = _workspace_root() / 'ast-engines' / 'markdown'
_MAIN = Path('src') / 'xy' / 'ai' / 'mcpc' / 'Main.ts'
_READY_LINES = {
    'markdown': re.compile('^markdown-remark ast engine listening on port (\\d+) '),
    'console': re.compile('^JavaScript console listening on 127\\.0\\.0\\.1:(\\d+)\\s*$')}

class NodeProcess(RpcProcess):
    stdout = subprocess.PIPE

    def __init__(self, mcp_url: str | None=None) -> None:
        super().__init__()
        self.mcp_url = mcp_url
        self._ports: dict[str, int] = {}
        self._runtime_dir: TemporaryDirectory | None = None

    def default_port(self) -> int:
        return int(os.environ.get('AST_MARKDOWN_PORT', '0'))

    def cwd(self) -> str:
        return str(_ENGINE_DIR)

    def env(self) -> dict[str, str]:
        env = {**os.environ, 'HOST': self.host, 'CONSOLE_PORT': '0'}
        if self.mcp_url is not None:
            if self._runtime_dir is None:
                self._runtime_dir = TemporaryDirectory(prefix='mcpc-node-')
            env['TMPDIR'] = self._runtime_dir.name
        return env

    def command(self, port: int) -> list[str]:
        argv = [os.environ.get('NODE', 'node'), str(_MAIN), str(port)]
        if self.mcp_url is not None:
            argv += ['--mcp-url', self.mcp_url]
        return argv

    def console_url(self) -> str:
        self._ensure_running()
        return f'http://{self.host}:{self._ports['console']}'

    def _wait_until_ready(self, port: int) -> None:
        process = self._process
        assert process is not None and process.stdout is not None
        output = process.stdout
        ready = Event()
        ports: dict[str, int] = {}

        def read_output() -> None:
            try:
                with output:
                    for line in output:
                        if not ready.is_set():
                            for name, pattern in _READY_LINES.items():
                                if (match := pattern.match(line)):
                                    ports[name] = int(match[1])
                                    break
                            if ports.keys() == _READY_LINES.keys():
                                ready.set()
            finally:
                ready.set()
        Thread(target=read_output, name='mcpc-node-output', daemon=True).start()
        if not ready.wait(self.startup_timeout):
            raise TimeoutError('The Node runtime did not announce its services.')
        if ports.keys() != _READY_LINES.keys():
            code = process.wait(timeout=1)
            stderr = process.stderr.read().strip() if process.stderr else ''
            raise RuntimeError(f'NodeProcess exited during startup (code {code}): {stderr}')
        self._ports = ports
        self._port = ports['markdown']

    def close(self) -> None:
        super().close()
        if self._runtime_dir is not None:
            self._runtime_dir.cleanup()
            self._runtime_dir = None