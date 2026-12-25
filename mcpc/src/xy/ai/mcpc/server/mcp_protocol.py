"""MCP protocol logic (lifecycle + tools feature).

This module is transport-agnostic: it takes a parsed JSON-RPC request plus the
owning :class:`Session` and returns a result payload (or raises
:class:`JsonRpcError`).  The Streamable HTTP transport wraps the return value
in a JSON-RPC envelope.
"""
import logging
import base64
from typing import Any
from xy.ai.mcpc.server import errors
from xy.ai.mcpc.config import ServerConfig
from xy.ai.mcpc.server.jsonrpc import JsonRpcRequest
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.tool_registry import Tool, ToolRegistry, normalize_result, ToolResult, text_content, attach_message
from xy.ai.mcpc.server.session import Session
from xy.ai.mcpc.tools.tool_context import AppEnvironment
from xy.ai.mcpc.tools.ask_user import TOOLNAME_ASK_USER
from xy.ai.mcpc.tools.ask_user import AskUserResult
logger = logging.getLogger('xy.ai.mcpc.protocol')
'# Methods a client may call before the initialize handshake has completed.'
_PRE_INIT_METHODS = {'initialize', 'ping'}

def _encode_cursor(offset: int) -> str:
    return base64.urlsafe_b64encode(str(offset).encode('ascii')).decode('ascii')

def _decode_cursor(cursor: str) -> int:
    try:
        offset = int(base64.urlsafe_b64decode(cursor.encode('ascii')).decode('ascii'))
    except (ValueError, TypeError):
        raise errors.invalid_params('Invalid pagination cursor', {'cursor': cursor})
    if offset < 0:
        raise errors.invalid_params('Invalid pagination cursor', {'cursor': cursor})
    return offset

class McpProtocol:
    """Dispatches MCP methods against a session."""

    def __init__(self, config: ServerConfig, registry: ToolRegistry, environment: AppEnvironment) -> None:
        self.config = config
        self.registry = registry
        self.environment = environment
        self._handlers = {
            'initialize': self._handle_initialize,
            'ping': self._handle_ping,
            'tools/list': self._handle_tools_list,
            'tools/call': self._handle_tools_call,
            'tools/enable': self._handle_tools_enable,
            'tools/disable': self._handle_tools_disable}

    def handle_request(self, session: Session, request: JsonRpcRequest, *, skip_control: bool=False, skip_spill: bool=False) -> Any:
        """Handle a JSON-RPC *request* and return its ``result`` payload.

        ``skip_control`` suppresses tool interception for this request,
        regardless of whether a :class:`ToolControlManager` is configured.
        It is set when the caller sends ``X-MCPC-CONTROL: off``.
        ``skip_spill`` returns oversized tool output inline for this request
        (``X-MCPC-SPILL: off``).
        """
        handler = self._handlers.get(request.method)
        if handler is None:
            raise errors.method_not_found(request.method)
        if request.method not in _PRE_INIT_METHODS and (not session.handshake_complete):
            raise errors.JsonRpcError(errors.NOT_INITIALIZED,
                                      "Session is not initialized; send an 'initialize' request first")
        if request.method == 'tools/call':
            return self._handle_tools_call(session, request.params, skip_control=skip_control, skip_spill=skip_spill)
        return handler(session, request.params)

    def handle_notification(self, session: Session, request: JsonRpcRequest) -> None:
        """Handle a JSON-RPC *notification*.

        Notifications are not "supported" in the sense that the server never
        acts on arbitrary ones and never emits any; the lifecycle
        ``notifications/initialized`` is accepted to complete the handshake.
        """
        if request.method == 'notifications/initialized':
            session.initialized = True

    def _handle_initialize(self, session: Session, params: dict[str, Any]) -> dict[str, Any]:
        requested = params.get('protocolVersion')
        if not isinstance(requested, str):
            raise errors.invalid_params('"protocolVersion" is required')
        negotiated = requested if requested in self.config.supported_protocol_versions else self.config.preferred_protocol_version
        session.client_info = params.get('clientInfo')
        session.client_capabilities = params.get('capabilities')
        session.touch()
        session.protocol_version = negotiated
        return {
            'protocolVersion': negotiated,
            'capabilities': {
                'tools': {
                    'listChanged': False}},
            'serverInfo': {
                'name': self.config.server_name,
                'title': self.config.server_title,
                'version': self.config.server_version},
            'instructions': self.config.instructions}

    def _handle_ping(self, session: Session, params: dict[str, Any]) -> dict[str, Any]:
        return {}

    def _handle_tools_list(self, session: Session, params: dict[str, Any]) -> dict[str, Any]:
        tools = self.registry.list_for_session(session)
        cursor = params.get('cursor')
        start = _decode_cursor(cursor) if cursor is not None else 0
        page_size = self.config.tools_page_size
        page = tools[start:start + page_size]
        result: dict[str, Any] = {'tools': [t.to_spec() for t in page]}
        if start + page_size < len(tools):
            result['nextCursor'] = _encode_cursor(start + page_size)
        return result

    def _handle_tools_enable(self, session: Session, params: dict[str, Any]) -> dict[str, Any]:
        return self._change_tools(session, params, enable=True)

    def _handle_tools_disable(self, session: Session, params: dict[str, Any]) -> dict[str, Any]:
        return self._change_tools(session, params, enable=False)

    def _change_tools(self, session: Session, params: dict[str, Any], *, enable: bool) -> dict[str, Any]:
        raw = params.get('ids')
        if not isinstance(raw, str):
            raise errors.invalid_params('"ids" must be a comma separated string')
        ids = [part.strip() for part in raw.split(',') if part.strip()]
        if not ids:
            raise errors.invalid_params('"ids" must contain at least one tool id')
        unknown = [i for i in ids if i not in self.registry and i != 'all' and (not self.registry.is_alias(i))]
        if unknown:
            raise errors.invalid_params(f'Unknown tools: {', '.join(unknown)}', {'ids': unknown})
        current = self.registry.expand_aliases(session.enabled_tools) - {_NO_TOOLS}
        changed = self.registry.expand_aliases(ids)
        session.set_enabled_tools(current | changed if enable else current - changed)
        return {'tools': sorted(session.enabled_tools)}

    def _validate_tool_call(self, session: Session, name: str, arguments: dict[str, Any]) -> Tool:
        tool = self.registry.get(name)
        '# Errors in finding the tool are protocol errors (spec, tools/call).'
        if tool is None or not self.registry.is_enabled(session, name):
            raise errors.invalid_params(f'Unknown or unavailable tool: {name}', {'name': name})
        _validate_arguments(tool.input_schema, arguments)
        return tool

    def _handle_tools_call(self, session: Session, params: dict[str, Any], *, skip_control: bool=False, skip_spill: bool=False) -> dict[str, Any]:
        name = params.get('name')
        if not isinstance(name, str) or not name:
            raise errors.invalid_params('"name" is required')
        arguments = params.get('arguments', {})
        if arguments is None:
            arguments = {}
        if not isinstance(arguments, dict):
            raise errors.invalid_params('"arguments" must be an object')
        tool = self._validate_tool_call(session, name, arguments)
        control = self.environment.control_manager if self.environment else None
        request_hint: str | None = None
        force_result_review = False
        request_number = 0
        if control is not None and (not skip_control):
            decision = control.submit_request(session, name, arguments)
            request_number = decision.request_number
            if not decision.approved:
                reason = decision.rejection_reason
                if name == TOOLNAME_ASK_USER:
                    return _ask_user_answer(reason or 'No answer given, anticipate and proceed')
                return ToolResult.failure(
                    f'Rejected by User: {reason}' if reason else 'Rejected by User. No reason was given; Reconsider your approach based on the requirements.').to_dict()
            if decision.modified_arguments is not None:
                arguments = decision.modified_arguments
                _validate_arguments(tool.input_schema, arguments)
            force_result_review = decision.force_result_review
            if decision.approval_hint:
                "# For ask_user, an approval hint *is* the human's answer."
                if name == TOOLNAME_ASK_USER:
                    return _ask_user_answer(decision.approval_hint)
                request_hint = decision.approval_hint
        context = ToolContext(session=session,
                              arguments=arguments,
                              registry=self.registry,
                              environment=self.environment,
                              spill_disabled=skip_spill,
                              validate_tool_call=lambda child,
                              args: self._validate_tool_call(session,
                                                             child,
                                                             args),
                              dispatch_tool_call=lambda child,
                              args: self._handle_tools_call(session,
                                                            {'name': child,
                                                             'arguments': args},
                                                            skip_control=skip_control,
                                                            skip_spill=skip_spill))
        '# Tool execution errors are reported inside the result (isError=true).'
        try:
            result = normalize_result(tool.handler(context))
        except errors.JsonRpcError:
            raise
        except KeyError as exc:
            result = ToolResult.failure(f"Tool '{name}' failed: missing required property {exc.args[0]!r}")
        except Exception as exc:
            '# noqa: BLE001 - surface as tool error result'
            result = ToolResult.failure(f"Tool '{name}' failed: {exc}")
        if control is not None and (not skip_control):
            decision = control.submit_result(
                session,
                name,
                result.to_dict(),
                request_number=request_number,
                auto_approve=result.auto_approve and (
                    not force_result_review))
            if not decision.approved:
                reason = decision.rejection_reason
                if name == TOOLNAME_ASK_USER:
                    return _ask_user_answer(reason or 'No answer given, anticipate and proceed')
                return ToolResult.failure(
                    f'Rejected by User: {reason}' if reason else 'Rejected by User. No reason was given; Reconsider your approach based on the requirements.').to_dict()
            hint_parts = [h for h in (request_hint, decision.approval_hint) if h]
            combined_hint = '\n'.join(hint_parts) if hint_parts else None
            if decision.modified_result is not None:
                result_dict = dict(decision.modified_result)
            else:
                result.message = combined_hint
                result_dict = result.to_dict()
            if combined_hint and name == TOOLNAME_ASK_USER:
                '# Same exception as in the request phase: for ask_user the hint is the answer.'
                return _ask_user_answer(combined_hint)
            if combined_hint and decision.modified_result is not None:
                attach_message(result_dict, combined_hint)
            return result_dict
        return result.to_dict()

def _ask_user_answer(answer: str) -> dict[str, Any]:
    return ToolResult.ok(AskUserResult(answer=answer)).to_dict()

def _validate_arguments(schema: dict[str, Any], arguments: dict[str, Any]) -> None:
    """Minimal recursive validation of *arguments* against an input JSON Schema.

    Checks ``required``, ``additionalProperties: false``, primitive ``type``,
    ``minimum``/``maximum``, ``minItems``, ``enum`` and recurses into nested
    ``properties`` and array ``items``. Other JSON Schema keywords are ignored.
    """
    _validate_value(schema, arguments, '')
_NO_TOOLS = 'None'
_TYPE_CHECKS: dict[str, Any] = {'string': str, 'number': (
    int, float), 'integer': int, 'boolean': bool, 'object': dict, 'array': list}

def _validate_value(schema: Any, value: Any, path: str) -> None:
    if not isinstance(schema, dict):
        return
    label = f"'{path}'" if path else 'arguments'
    expected = schema.get('type')
    py_type = _TYPE_CHECKS.get(expected) if isinstance(expected, str) else None
    if py_type is not None:
        '# bool is a subclass of int; guard the integer/number cases explicitly.'
        if expected in ('number', 'integer') and isinstance(value, bool):
            ok = False
        else:
            ok = isinstance(value, py_type)
        if not ok:
            raise errors.invalid_params(
                f'Argument {label} must be of type {expected}', {
                    'argument': path, 'expectedType': expected})
    enum = schema.get('enum')
    if isinstance(enum, list) and value not in enum:
        raise errors.invalid_params(f'Argument {label} must be one of {enum}', {'argument': path, 'enum': enum})
    if expected in ('number', 'integer'):
        minimum = schema.get('minimum')
        if isinstance(minimum, (int, float)) and value < minimum:
            raise errors.invalid_params(
                f'Argument {label} must be >= {minimum}', {
                    'argument': path, 'minimum': minimum})
        maximum = schema.get('maximum')
        if isinstance(maximum, (int, float)) and value > maximum:
            raise errors.invalid_params(
                f'Argument {label} must be <= {maximum}', {
                    'argument': path, 'maximum': maximum})
    if isinstance(value, dict):
        _validate_object(schema, value, path)
    elif isinstance(value, list):
        min_items = schema.get('minItems')
        if isinstance(min_items, int) and len(value) < min_items:
            raise errors.invalid_params(
                f'Argument {label} must have at least {min_items} item(s)', {
                    'argument': path, 'minItems': min_items})
        item_schema = schema.get('items')
        for index, element in enumerate(value):
            _validate_value(item_schema, element, f'{path}[{index}]')

def _validate_object(schema: dict[str, Any], value: dict[str, Any], path: str) -> None:
    where = f" in '{path}'" if path else ''
    required = schema.get('required', [])
    missing = [key for key in required if key not in value]
    if missing:
        raise errors.invalid_params(
            f'Missing required argument(s){where}: {
                ', '.join(missing)}', {
                    'missing': missing, 'path': path})
    properties = schema.get('properties', {})
    if schema.get('additionalProperties') is False:
        unexpected = [key for key in value if key not in properties]
        if unexpected:
            raise errors.invalid_params(f'Unexpected argument(s){where}: {', '.join(map(str, unexpected))}', {
                                        'unexpected': unexpected, 'path': path})
    for key, item in value.items():
        prop = properties.get(key)
        if isinstance(prop, dict):
            _validate_value(prop, item, f'{path}.{key}' if path else key)