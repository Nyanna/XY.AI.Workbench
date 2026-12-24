"""OpenAPI/REST backend: operations of a YAML schema become the functions of an MCP.

The function ID is the ``operationId`` (``<method>_<path>`` if absent). The
input object holds one property per path/query/header parameter, plus ``body``
for the JSON request body.
"""
import re
import threading
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass
from pathlib import Path
from typing import Any
from xy.ai.mcpc.server.json_codec import JsonCodec
from xy.ai.mcpc.tools.mcp_hub.backends import Backend, RemoteTool
from xy.ai.mcpc.tools.mcp_hub.config import McpHubError, McpSpec
__all__ = ['OpenApiBackend']
_METHODS = ('get', 'put', 'post', 'delete', 'patch', 'head', 'options')
_PARAMETER_LOCATIONS = ('path', 'query', 'header')
_BODY_PROPERTY = 'body'
_NON_WORD = re.compile('\\W+')

@dataclass(frozen=True)
class _Parameter:
    name: str
    location: str
    required: bool

@dataclass(frozen=True)
class _Operation:
    method: str
    path: str
    parameters: tuple[_Parameter, ...]
    has_body: bool
    body_required: bool
    tool: RemoteTool

def _load_document(path: str) -> dict[str, Any]:
    try:
        import yaml
    except ImportError as exc:
        raise McpHubError("Reading OpenAPI schemas requires the 'pyyaml' package.") from exc
    try:
        document = yaml.safe_load(Path(path).read_text(encoding='utf-8'))
    except (OSError, UnicodeDecodeError, yaml.YAMLError) as exc:
        raise McpHubError(f"Failed to read OpenAPI schema '{path}': {exc}") from exc
    if not isinstance(document, dict) or not isinstance(document.get('paths'), dict):
        raise McpHubError(f"OpenAPI schema '{path}' has no 'paths' object.")
    return document

def _resolve(node: Any, document: dict[str, Any], stack: tuple[str, ...]=()) -> Any:
    """Inline every local ``$ref`` of *node*; recursive references are cut off."""
    if isinstance(node, list):
        return [_resolve(item, document, stack) for item in node]
    if not isinstance(node, dict):
        return node
    ref = node.get('$ref')
    if isinstance(ref, str):
        if not ref.startswith('#/'):
            return {'description': f'External reference {ref} is not resolved.'}
        if ref in stack:
            return {'type': 'object', 'description': f'Recursive reference to {ref}.'}
        target: Any = document
        for part in ref[2:].split('/'):
            part = part.replace('~1', '/').replace('~0', '~')
            if not isinstance(target, dict) or part not in target:
                return {'description': f'Unresolved reference {ref}.'}
            target = target[part]
        return _resolve(target, document, (*stack, ref))
    return {key: _resolve(value, document, stack) for key, value in node.items()}

def _with_description(schema: Any, description: Any) -> dict[str, Any]:
    result = dict(schema) if isinstance(schema, dict) else {}
    if isinstance(description, str) and description and ('description' not in result):
        result['description'] = description
    return result

def _json_body_schema(request_body: dict[str, Any]) -> dict[str, Any] | None:
    content = request_body.get('content')
    if not isinstance(content, dict):
        return None
    media_types = [m for m in content if m == 'application/json'] or [m for m in content if m.endswith('json')]
    if not media_types:
        return None
    media = content[media_types[0]]
    schema = media.get('schema') if isinstance(media, dict) else None
    return _with_description(schema or {}, request_body.get('description'))

def _operation_id(method: str, path: str, raw: dict[str, Any], taken: set[str]) -> str:
    base = raw.get('operationId')
    if not isinstance(base, str) or not base:
        base = method + '_' + _NON_WORD.sub('_', path).strip('_')
    name, counter = (base, 1)
    while name in taken:
        counter += 1
        name = f'{base}_{counter}'
    taken.add(name)
    return name

def _build_operations(document: dict[str, Any]) -> dict[str, _Operation]:
    operations: dict[str, _Operation] = {}
    taken: set[str] = set()
    for path, item in document['paths'].items():
        if not isinstance(item, dict):
            continue
        shared = _resolve(item.get('parameters') or [], document)
        for method in _METHODS:
            raw = item.get(method)
            if not isinstance(raw, dict):
                continue
            merged: dict[tuple[str, str], dict[str, Any]] = {}
            for param in (*shared, *_resolve(raw.get('parameters') or [], document)):
                if isinstance(param, dict) and param.get('in') in _PARAMETER_LOCATIONS and param.get('name'):
                    merged[param['in'], param['name']] = param
            properties: dict[str, Any] = {}
            required: list[str] = []
            parameters: list[_Parameter] = []
            for (location, name), param in merged.items():
                is_required = bool(param.get('required')) or location == 'path'
                properties[name] = _with_description(
                    _resolve(
                        param.get('schema') or {
                            'type': 'string'},
                        document),
                    param.get('description'))
                parameters.append(_Parameter(name=name, location=location, required=is_required))
                if is_required:
                    required.append(name)
            body_schema = None
            request_body = _resolve(raw.get('requestBody'), document)
            if isinstance(request_body, dict):
                body_schema = _json_body_schema(request_body)
            body_required = bool(body_schema is not None and request_body.get('required'))
            if body_schema is not None:
                properties[_BODY_PROPERTY] = body_schema
                if body_required:
                    required.append(_BODY_PROPERTY)
            summary = str(raw.get('summary') or '')
            detail = str(raw.get('description') or '')
            description = '\n\n'.join((part for part in (summary, detail) if part)) or f'{method.upper()} {path}'
            input_schema: dict[str, Any] = {'type': 'object', 'properties': properties}
            if required:
                input_schema['required'] = required
            name = _operation_id(method, path, raw, taken)
            operations[name] = _Operation(
                method=method,
                path=path,
                parameters=tuple(parameters),
                has_body=body_schema is not None,
                body_required=body_required,
                tool=RemoteTool(
                    name=name,
                    description=description,
                    input_schema=input_schema))
    return operations

def _query_value(value: Any) -> Any:
    if isinstance(value, bool):
        return 'true' if value else 'false'
    if isinstance(value, list):
        return [_query_value(item) for item in value]
    if isinstance(value, dict):
        return JsonCodec.encode(value, compact=True)
    return value

class OpenApiBackend(Backend):
    """REST calls derived from an OpenAPI schema, sent to the configured host."""

    def __init__(self, spec: McpSpec) -> None:
        self._spec = spec
        self._operations: dict[str, _Operation] | None = None
        self._lock = threading.Lock()

    def _get_operations(self) -> dict[str, _Operation]:
        with self._lock:
            if self._operations is None:
                self._operations = _build_operations(_load_document(self._spec.schema or ''))
            return self._operations

    def list_tools(self) -> list[RemoteTool]:
        return [operation.tool for operation in self._get_operations().values()]

    def call(self, name: str, arguments: dict[str, Any]) -> Any:
        operation = self._get_operations().get(name)
        if operation is None:
            raise McpHubError(f"Unknown operation '{name}'.")
        known = {p.name for p in operation.parameters} | ({_BODY_PROPERTY} if operation.has_body else set())
        unknown = sorted(set(arguments) - known)
        if unknown:
            raise McpHubError(f"Unknown argument(s) for '{name}': {', '.join(unknown)}.")
        path = operation.path
        query: dict[str, Any] = {}
        headers = {'Accept': 'application/json, text/plain;q=0.9, */*;q=0.5', **self._spec.headers}
        for param in operation.parameters:
            if param.name not in arguments:
                if param.required:
                    raise McpHubError(f"Missing required argument '{param.name}' for '{name}'.")
                continue
            value = arguments[param.name]
            if param.location == 'path':
                path = path.replace('{' + param.name + '}', urllib.parse.quote(str(_query_value(value)), safe=''))
            elif param.location == 'query':
                query[param.name] = _query_value(value)
            else:
                headers[param.name] = str(_query_value(value))
        body = arguments.get(_BODY_PROPERTY)
        if operation.body_required and body is None:
            raise McpHubError(f"Missing required argument '{_BODY_PROPERTY}' for '{name}'.")
        data = None
        if body is not None:
            data = JsonCodec.encode_bytes(body)
            headers.setdefault('Content-Type', 'application/json')
        url = self._spec.url.rstrip('/') + path
        if query:
            url += '?' + urllib.parse.urlencode(query, doseq=True)
        request = urllib.request.Request(url, data=data, method=operation.method.upper(), headers=headers)
        return self._send(request)

    def _send(self, request: urllib.request.Request) -> Any:
        try:
            with urllib.request.urlopen(request, timeout=self._spec.timeout) as resp:
                status = resp.status
                content_type = resp.headers.get('Content-Type', '')
                text = resp.read().decode('utf-8', 'replace')
        except urllib.error.HTTPError as exc:
            detail = exc.read().decode('utf-8', 'replace')[:500]
            raise McpHubError(f'HTTP {exc.code} from {request.full_url}: {detail}') from exc
        except (urllib.error.URLError, OSError) as exc:
            raise McpHubError(f'Cannot reach {request.full_url}: {exc}') from exc
        if not text.strip():
            return {'status': status}
        if 'json' in content_type:
            parsed = JsonCodec.try_decode(text)
            if parsed is not None:
                return parsed
        return text