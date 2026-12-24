"""Parsing of the ``mcps`` section of ``commands.json``.

File format::

    {
      "spill_to_disk": true,
      "mcps": {
        "github": {
          "protocol": "http",
          "url": "https://example.com/mcp",
          "headers": {"Authorization": "Bearer ${GITHUB_TOKEN}"},
          "allow": ["search_code"]
        },
        "events": {"protocol": "sse", "url": "https://example.com/sse", "deny": ["delete_event"]},
        "petstore": {
          "protocol": "openapi",
          "schema": "/abs/path/openapi.yaml",
          "host": "https://petstore.example.com/v1"
        }
      }
    }

``allow`` (everything forbidden except the listed function IDs) and ``deny``
(everything allowed except the listed function IDs) are mutually exclusive.
"""
import json
import os
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any
from xy.ai.mcpc.tools.bash.run_command import COMMANDS_FILE
__all__ = ['McpHubError', 'McpSpec', 'PROTOCOLS', 'load_mcps', 'commands_path']
PROTOCOLS = ('http', 'sse', 'openapi')
DEFAULT_TIMEOUT = 180.0

class McpHubError(Exception):
    """Raised when an MCP cannot be configured, reached or called."""

@dataclass(frozen=True)
class McpSpec:
    """One entry of the ``mcps`` section.

    Attributes:
        id: MCP ID.
        protocol: ``http`` (Streamable HTTP), ``sse`` (legacy HTTP+SSE) or ``openapi``.
        url: MCP endpoint (``http``/``sse``) or target host including any base path (``openapi``).
        schema: Absolute path to the OpenAPI YAML schema (``openapi`` only).
        headers: Static request headers; ``$VAR``/``${VAR}`` are expanded from the environment.
        timeout: Request timeout in seconds.
        allow: If set, only these function IDs are permitted.
        deny: Function IDs that are not permitted (ignored when ``allow`` is set).
        spill_to_disk: If false, oversized call results are returned inline instead of being written to a file.
    """
    id: str
    protocol: str
    url: str
    schema: str | None = None
    headers: dict[str, str] = field(default_factory=dict)
    timeout: float = DEFAULT_TIMEOUT
    allow: frozenset[str] | None = None
    deny: frozenset[str] = frozenset()
    spill_to_disk: bool = True

    def permits(self, function_id: str) -> bool:
        if self.allow is not None:
            return function_id in self.allow
        return function_id not in self.deny

def commands_path(root: str) -> Path:
    path = Path(root)
    if not path.is_absolute():
        raise McpHubError('root must be an absolute path.')
    return path / COMMANDS_FILE

def _id_list(mcp_id: str, raw: Any, key: str) -> frozenset[str] | None:
    if raw is None:
        return None
    if not isinstance(raw, list) or not all((isinstance(item, str) for item in raw)):
        raise McpHubError(f"'{COMMANDS_FILE}': mcp '{mcp_id}': '{key}' must be a list of function IDs.")
    return frozenset(raw)

def _text(mcp_id: str, raw: dict[str, Any], key: str, *, required: bool) -> str | None:
    value = raw.get(key)
    if value is None:
        if required:
            raise McpHubError(f"'{COMMANDS_FILE}': mcp '{mcp_id}': '{key}' is required.")
        return None
    if not isinstance(value, str) or not value:
        raise McpHubError(f"'{COMMANDS_FILE}': mcp '{mcp_id}': '{key}' must be a non-empty string.")
    return value

def _parse_spec(mcp_id: str, raw: Any, default_spill: bool) -> McpSpec:
    if '/' in mcp_id or not mcp_id:
        raise McpHubError(f"'{COMMANDS_FILE}': mcp ID '{mcp_id}' must be non-empty and must not contain '/'.")
    if not isinstance(raw, dict):
        raise McpHubError(f"'{COMMANDS_FILE}': mcp '{mcp_id}' must be an object.")
    protocol = raw.get('protocol')
    if protocol not in PROTOCOLS:
        raise McpHubError(f"'{COMMANDS_FILE}': mcp '{mcp_id}': 'protocol' must be one of {', '.join(PROTOCOLS)}.")
    schema: str | None = None
    if protocol == 'openapi':
        url = _text(mcp_id, raw, 'host', required=True)
        schema = _text(mcp_id, raw, 'schema', required=True)
        if not Path(schema).is_absolute():
            raise McpHubError(f"'{COMMANDS_FILE}': mcp '{mcp_id}': 'schema' must be an absolute path.")
    else:
        url = _text(mcp_id, raw, 'url', required=True)
    headers = raw.get('headers', {})
    if not isinstance(headers, dict) or not all((isinstance(k, str) and isinstance(v, str) for k, v in headers.items())):
        raise McpHubError(f"'{COMMANDS_FILE}': mcp '{mcp_id}': 'headers' must be an object of strings.")
    timeout = raw.get('timeout', DEFAULT_TIMEOUT)
    if isinstance(timeout, bool) or not isinstance(timeout, (int, float)) or timeout <= 0:
        raise McpHubError(f"'{COMMANDS_FILE}': mcp '{mcp_id}': 'timeout' must be a positive number.")
    spill = raw.get('spill_to_disk', default_spill)
    if not isinstance(spill, bool):
        raise McpHubError(f"'{COMMANDS_FILE}': mcp '{mcp_id}': 'spill_to_disk' must be a boolean.")
    allow = _id_list(mcp_id, raw.get('allow'), 'allow')
    deny = _id_list(mcp_id, raw.get('deny'), 'deny')
    if allow is not None and deny is not None:
        raise McpHubError(f"'{COMMANDS_FILE}': mcp '{mcp_id}': 'allow' and 'deny' are mutually exclusive.")
    return McpSpec(
        id=mcp_id,
        protocol=protocol,
        url=url,
        schema=schema,
        headers={
            k: os.path.expandvars(v) for k,
            v in headers.items()},
        timeout=float(timeout),
        allow=allow,
        deny=deny or frozenset(),
        spill_to_disk=spill)

def load_mcps(root: str) -> dict[str, McpSpec]:
    """Load the ``mcps`` section of ``commands.json`` in *root* (empty if the section is absent)."""
    path = commands_path(root)
    if not path.is_file():
        raise McpHubError(f"'{COMMANDS_FILE}' not found in project root.")
    try:
        data = json.loads(path.read_text(encoding='utf-8'))
    except (OSError, ValueError) as exc:
        raise McpHubError(f"Failed to read '{COMMANDS_FILE}': {exc}") from exc
    if not isinstance(data, dict):
        raise McpHubError(f"'{COMMANDS_FILE}' must contain a JSON object.")
    default_spill = data.get('spill_to_disk', True)
    if not isinstance(default_spill, bool):
        raise McpHubError(f"'{COMMANDS_FILE}': 'spill_to_disk' must be a boolean.")
    mcps = data.get('mcps', {})
    if not isinstance(mcps, dict):
        raise McpHubError(f"'{COMMANDS_FILE}': 'mcps' must be an object mapping IDs to MCP configurations.")
    return {mcp_id: _parse_spec(mcp_id, raw, default_spill) for mcp_id, raw in mcps.items()}