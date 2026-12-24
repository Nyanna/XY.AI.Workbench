"""Evaluate JavaScript through the Markdown server's console API."""
import json
import re
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen
from xy.ai.mcpc.tools.results import RawPayload
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.tool_context import AppEnvironment

class JsScriptTool(ToolDefinition):
    name = 'js_script'
    description = 'Evaluate JavaScript in a persistent DOM console. Use Object.keys(mcpTools) to list registered tools and mcpTools[name].inputSchema to inspect their arguments. Call a tool with await toolName({ ... }) or await mcpTools[name]({ ... }). File (fs), Web (fetch) or include (require) operations are unavailable.'
    input_schema = {'type': 'object', 'additionalProperties': False, 'required': ['script'], 'properties': {
        'script': {'type': 'string', 'description': 'JavaScript to evaluate', 'examples': ["$$('article p').length"]}}}

    def __init__(self, environment: AppEnvironment) -> None:
        self._environment = environment

    def handle(self, ctx: ToolContext) -> ToolResult:
        process = self._environment.node_process
        if process is None:
            return ToolResult.failure('JavaScript evaluation requires an Node AST server.')
        session_id = ctx.session.id
        if not re.fullmatch('[A-Za-z0-9_-]{1,128}', session_id):
            return ToolResult.failure('The MCP session ID is not a valid JavaScript console session ID.')
        try:
            request = Request(process.console_url() + '/console',
                              data=json.dumps({'script': ctx.arguments['script']}).encode('utf-8'),
                              headers={'Content-Type': 'application/json',
                                       'Accept': 'application/json',
                                       'Session-Id': session_id},
                              method='POST')
            with urlopen(request, timeout=130) as response:
                payload = json.load(response)
            return ToolResult.ok(RawPayload(payload, reason='The console API defines the result shape.'))
        except HTTPError as exc:
            with exc:
                try:
                    message = json.load(exc).get('message')
                except (ValueError, AttributeError):
                    message = None
            return ToolResult.failure(f'JavaScript console returned HTTP {exc.code}: {message or exc.reason}')
        except (URLError, OSError, ValueError, RuntimeError) as exc:
            return ToolResult.failure(f'JavaScript console request failed: {exc}')

def register(registry: ToolRegistry, environment: AppEnvironment) -> None:
    registry.register(JsScriptTool(environment))