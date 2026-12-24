"""Assembling and running the MCP Controller HTTP server."""
import logging
import socket
from fnmatch import fnmatchcase
from http.server import ThreadingHTTPServer
from collections.abc import Callable, Iterable
from typing import Any
from xy.ai.mcpc.cli import CliSessionManager
from xy.ai.mcpc.config import ServerConfig
from xy.ai.mcpc.tools.tool_context import AppEnvironment
from xy.ai.mcpc.control import ToolControlManager
from xy.ai.mcpc.utils.logging_utils import CommunicationLog
from xy.ai.mcpc.server.mcp_protocol import McpProtocol
from xy.ai.mcpc.tools import register_tools
from xy.ai.mcpc.tools.tool_registry import ToolRegistry
from xy.ai.mcpc.tools.function_registry import FunctionRegistry
from xy.ai.mcpc.server.session import SessionStore
from xy.ai.mcpc.tools.agent.profiles import DEFAULT_PROFILES, ProfileRegistry
from xy.ai.mcpc.server.http_transport import StreamableHttpHandler
from xy.ai.mcpc.server.ws_transport import WebSocketMcpServer
logger = logging.getLogger('xy.ai.mcpc')

class McpHTTPServer(ThreadingHTTPServer):
    """Threaded HTTP server carrying the shared MCP component graph."""
    daemon_threads = True
    allow_reuse_address = True

    def __init__(self, config: ServerConfig, protocol: McpProtocol, sessions: SessionStore, comm_log: CommunicationLog, environment: AppEnvironment) -> None:
        self.config = config
        self.protocol = protocol
        self.sessions = sessions
        self.comm_log = comm_log
        self.environment = environment
        self.logger = logger
        super().__init__((config.host, config.port), StreamableHttpHandler)
        environment.node_callback_url = self._url(
            '127.0.0.1') if self.server_address[0] == '0.0.0.0' else self.endpoint_url
        environment.activate()

    def server_close(self) -> None:
        self.environment.deactivate()
        try:
            self.environment.close_node_process()
        finally:
            super().server_close()

    def get_request(self):
        """Accept a connection and enable TCP keepalive.

        Long-blocking tool-call requests (waiting for human approval) keep the
        HTTP connection open for up to 24 h.  Without keepalive, NAT gateways
        and proxies typically drop idle TCP connections after 5–15 minutes.
        """
        conn, addr = super().get_request()
        conn.setsockopt(socket.SOL_SOCKET, socket.SO_KEEPALIVE, 1)
        '# Start probing after 60 s of inactivity, retry every 10 s, drop'
        '# after 6 consecutive failures (= ~1 minute of unresponsiveness).'
        if hasattr(socket, 'TCP_KEEPIDLE'):
            conn.setsockopt(socket.IPPROTO_TCP, socket.TCP_KEEPIDLE, 60)
        if hasattr(socket, 'TCP_KEEPINTVL'):
            conn.setsockopt(socket.IPPROTO_TCP, socket.TCP_KEEPINTVL, 10)
        if hasattr(socket, 'TCP_KEEPCNT'):
            conn.setsockopt(socket.IPPROTO_TCP, socket.TCP_KEEPCNT, 6)
        return (conn, addr)

    @property
    def endpoint_url(self) -> str:
        return self._url(self.server_address[0])

    def _url(self, host: str) -> str:
        path = self.config.path.lstrip('/')
        return f'http://{host}:{self.server_address[1]}/{path}'

def build_server(config: ServerConfig | None=None, registry: ToolRegistry | None=None, *, enable_control: bool=True, builtin_tools: 'bool | Iterable[str]'=True, extra_tools: 'Callable[[ToolRegistry, AppEnvironment], None] | None'=None) -> McpHTTPServer:
    """Construct (but do not start) an :class:`McpHTTPServer`.
    """
    logger.debug('Aquiring config')
    config = config or ServerConfig()
    logger.debug('Reading profiles')
    profiles = ProfileRegistry(list(DEFAULT_PROFILES))
    logger.debug('Initialising Session-Store')
    sessions = SessionStore()
    logger.debug('Initialising CLI-Manager')
    cli_manager = CliSessionManager(
        log_dir=config.cli_log_dir,
        ttl_seconds=config.agent_session_ttl_seconds,
        response_timeout=config.agent_response_timeout_seconds)
    control_manager: ToolControlManager | None = None
    if enable_control:
        logger.debug('Initialising Tool-Control-Manager')
        control_manager = ToolControlManager(timeout=config.agent_response_timeout_seconds)
    logger.debug('Initialising Tool-Registry')
    registry_given = registry is not None
    if registry is None:
        registry = ToolRegistry()
    logger.debug('Initialising Function-Registry')
    functions = FunctionRegistry()
    '# The environment is built before tools are registered so registration'
    '# can inject it into the handlers that need it (see register_tools()).'
    environment = AppEnvironment(
        config=config,
        registry=registry,
        functions=functions,
        sessions=sessions,
        cli_manager=cli_manager,
        profiles=profiles,
        control_manager=control_manager)
    if not registry_given and builtin_tools is not False:
        if builtin_tools is not True:
            patterns = tuple(builtin_tools)
            registry.registration_filter = lambda name: any((fnmatchcase(name, p) for p in patterns))
        try:
            register_tools(registry, environment)
        finally:
            registry.registration_filter = None
    if extra_tools is not None:
        extra_tools(registry, environment)
    protocol = McpProtocol(config, registry, environment)
    logger.debug('Initialising Communication-Log')
    comm_log = CommunicationLog(config.log_dir)
    return McpHTTPServer(config, protocol, sessions, comm_log, environment)

def build_ws_server(server: McpHTTPServer) -> WebSocketMcpServer | None:
    """Build the WebSocket transport sharing *server*'s component graph.

    Returns ``None`` (after logging a warning) when the transport is disabled
    via configuration, or when the optional ``websockets`` dependency is not
    installed — the HTTP transport keeps working either way.
    """
    if not server.config.ws_enabled:
        logger.info('WebSocket transport disabled (ws_enabled=False)')
        return None
    try:
        return WebSocketMcpServer(server.config, server.protocol, server.sessions, server.comm_log, server.environment)
    except RuntimeError as exc:
        logger.warning('WebSocket transport unavailable: %s', exc)
        return None

def run(config: ServerConfig | None=None, **build_kwargs: Any) -> None:
    """Build a server from *config* and serve until interrupted."""
    server = build_server(config, **build_kwargs)
    logger.info('MCP Controller listening on %s', server.endpoint_url)
    logger.info('Session header: %s | log dir: %s', server.config.session_header, server.comm_log.directory)
    ws_server = build_ws_server(server)
    if ws_server is not None:
        ws_server.start()
        logger.info('MCP Controller (WebSocket) listening on %s', ws_server.endpoint_url)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        '# pragma: no cover - interactive'
        logger.info('Shutting down')
    finally:
        if ws_server is not None:
            ws_server.stop()
        server.environment.cli_manager.shutdown()
        server.shutdown()
        server.server_close()