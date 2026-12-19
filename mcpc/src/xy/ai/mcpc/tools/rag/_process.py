"""Process configuration for the local xyrag server."""
import os
import socket
from pathlib import Path
from xy.ai.mcpc.tools.ast.rpc._process import RpcProcess
import shutil

def _binary() -> Path:
    if (override := os.environ.get('XYRAG_BINARY')):
        return Path(override).expanduser().resolve()
    for parent in Path(__file__).resolve().parents:
        base = parent / 'rag' / 'base'
        if base.is_dir():
            return base / '.bin' / 'release' / 'xyrag'
    raise RuntimeError('Could not locate rag/base; set XYRAG_BINARY to the xyrag executable.')

def _cuda_home() -> Path | None:
    for name in ('CUDA_HOME', 'CUDA_PATH'):
        value = os.environ.get(name)
        if value and (Path(value) / 'bin' / 'nvcc').is_file():
            return Path(value)
    if shutil.which('nvcc'):
        return None
    candidates = [Path('/usr/local/cuda'), *sorted(Path('/usr/local').glob('cuda-*'), reverse=True)]
    return next((path for path in candidates if (path / 'bin' / 'nvcc').is_file()), None)

class RagProcess(RpcProcess):

    def default_port(self) -> int:
        value = os.environ.get('XYRAG_PORT', '7143')
        try:
            port = int(value)
        except ValueError:
            port = 0
        if not 1 <= port <= 65535:
            raise RuntimeError('XYRAG_PORT must be an integer between 1 and 65535.')
        return port

    def command(self, port: int) -> list[str]:
        binary = _binary()
        if not binary.is_file() or not os.access(binary, os.X_OK):
            raise RuntimeError(f'xyrag is not executable at {binary}; build it or set XYRAG_BINARY.')
        try:
            with socket.socket() as sock:
                sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                sock.bind((self.host, port))
        except OSError as exc:
            raise RuntimeError(
                f'Cannot bind xyrag to {
                    self.host}:{port}; set XYRAG_PORT to a free port: {exc}') from exc
        return [str(binary), '--server', '--port', str(port)]

    def env(self) -> dict[str, str] | None:
        cuda_home = _cuda_home()
        if cuda_home is None:
            return None
        env = dict(os.environ)
        env['CUDA_HOME'] = str(cuda_home)
        env['PATH'] = f'{cuda_home / 'bin'}{os.pathsep}{env.get('PATH', '')}'
        return env