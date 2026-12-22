"""Run an ordered list of MCP tool calls through the regular dispatcher."""
from dataclasses import dataclass
from typing import Any
from xy.ai.mcpc.server import errors
from xy.ai.mcpc.tools.results import SinglePayload
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult

@dataclass(frozen=True, kw_only=True)
class MultiCallResult(SinglePayload):
    id: str | None
    results: list[dict[str, Any]]

    def payload(self) -> dict[str, Any]:
        """# The nested MCP results have already been reviewed; do not compact them."""
        payload: dict[str, Any] = {'results': self.results}
        if self.id is not None:
            payload['id'] = self.id
        return payload

class MultiCallTool(ToolDefinition):
    name = 'multi_call'
    title = 'Call multiple tools'
    description = 'Run an ordered list of tool calls in the current session. Each call is checked and reviewed independently.'
    input_schema = {
        'type': 'object', 'properties': {
            'id': {
                'type': 'string', 'description': 'Optional group call ID for result correlation.'}, 'calls': {
                    'type': 'array', 'minItems': 1, 'items': {
                        'type': 'object', 'properties': {
                            'id': {
                                'type': 'string', 'description': 'Optional subcall ID for result correlation.'}, 'tool': {
                                    'type': 'string'}, 'reason': {
                                        'type': 'string', 'description': 'Specific reason for this subcall.'}, 'arguments': {
                                            'type': 'object', 'description': 'Arguments for the named tool.'}}, 'required': [
                                                'tool', 'reason'], 'additionalProperties': False}}}, 'required': ['calls'], 'additionalProperties': False}
    output_schema = {
        'type': 'object', 'properties': {
            'id': {
                'type': 'string'}, 'results': {
                    'type': 'array', 'items': {
                        'type': 'object', 'properties': {
                            'index': {
                                'type': 'integer'}, 'id': {
                                    'type': 'string'}, 'tool': {
                                        'type': 'string'}, 'result': {
                                            'type': 'object', 'description': 'The child MCP CallToolResult.'}}, 'required': [
                                                'index', 'tool', 'result']}}}, 'required': ['results']}

    def handle(self, ctx: ToolContext) -> ToolResult:
        validate = ctx.validate_tool_call
        dispatch = ctx.dispatch_tool_call
        if validate is None or dispatch is None:
            return ToolResult.failure('multi_call requires an MCP tool dispatcher.')
        '# Preflight the entire list as approved before a child can have side effects.'
        prepared: list[tuple[dict[str, Any], dict[str, Any]]] = []
        seen_ids: set[str] = set()
        for index, call in enumerate(ctx.arguments['calls']):
            name = call['tool']
            item: dict[str, Any] = {'index': index, 'tool': name}
            call_id = call.get('id', '')
            if call_id.strip():
                if call_id in seen_ids:
                    raise errors.invalid_params(f'Duplicate subcall ID at calls[{index}]: {call_id}')
                seen_ids.add(call_id)
                item['id'] = call_id
            arguments = dict(call.get('arguments', {}))
            reason = call['reason']
            if 'reason' in arguments and arguments['reason'] != reason:
                raise errors.invalid_params(f'Conflicting reasons at calls[{index}]')
            arguments['reason'] = reason
            try:
                validate(name, arguments)
            except errors.JsonRpcError as exc:
                raise errors.invalid_params(f'Invalid calls[{index}] ({name}): {exc.message}', exc.data) from exc
            prepared.append((item, arguments))
        results: list[dict[str, Any]] = []
        for item, arguments in prepared:
            try:
                item['result'] = dispatch(item['tool'], arguments)
            except errors.JsonRpcError as exc:
                '# Preserve earlier results when a later dispatch fails (e.g. edited arguments are invalid).'
                item['result'] = ToolResult.failure(exc.message).to_dict()
            results.append(item)
        group_id = ctx.arguments.get('id', '')
        return ToolResult.ok(MultiCallResult(id=group_id if group_id.strip() else None, results=results))

def register_multi_call_tool(registry: ToolRegistry) -> None:
    registry.register(MultiCallTool())