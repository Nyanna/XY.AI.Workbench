import json
import urllib.request
import pytest
from xy.ai.mcpc.embedded import EmbeddedMcpc, FunctionTool, ToolProvider
from xy.ai.mcpc.server import errors
PROTOCOL = '2025-06-18'
SCHEMA = {'type': 'object', 'properties': {}}

class Provider(ToolProvider):

    def tools(self, environment):
        return [FunctionTool(name, name, SCHEMA, lambda ctx: 'ok') for name in ('alpha', 'beta', 'gamma')]

class Client:

    def __init__(self, mcpc, session_id):
        self.url = mcpc.url
        self.session_id = session_id
        self._id = 0
        self.rpc(
            'initialize', {
                'protocolVersion': PROTOCOL, 'capabilities': {}, 'clientInfo': {
                    'name': 'pytest', 'version': '1'}})
        self.rpc('notifications/initialized', notify=True)

    def rpc(self, method, params=None, notify=False):
        body = {'jsonrpc': '2.0', 'method': method}
        if params is not None:
            body['params'] = params
        if not notify:
            self._id += 1
            body['id'] = self._id
        headers = {'Content-Type': 'application/json',
                   'Accept': 'application/json, text/event-stream',
                   'X-MCPC-SESSION-ID': self.session_id}
        request = urllib.request.Request(self.url, json.dumps(body).encode(), headers)
        with urllib.request.urlopen(request, timeout=20) as response:
            text = response.read().decode()
        return json.loads(text) if text.strip() else None

    def names(self):
        return sorted((t['name'] for t in self.rpc('tools/list', {})['result']['tools']))

    def enable(self, ids):
        return self.rpc('tools/enable', {'ids': ids})

    def disable(self, ids):
        return self.rpc('tools/disable', {'ids': ids})

@pytest.fixture
def mcpc():
    with EmbeddedMcpc(builtin_tools=False, tools=[Provider()]) as server:
        yield server

def client(mcpc, tools):
    return Client(mcpc, mcpc.open_session(tools=tools))

def test_enable_adds_tools(mcpc):
    c = client(mcpc, {'alpha'})
    assert c.enable('beta,gamma')['result'] == {'tools': ['alpha', 'beta', 'gamma']}
    assert c.names() == ['alpha', 'beta', 'gamma']

def test_disable_removes_tools(mcpc):
    c = client(mcpc, {'alpha', 'beta', 'gamma'})
    assert c.disable('alpha,gamma')['result'] == {'tools': ['beta']}
    assert c.names() == ['beta']

def test_enable_is_idempotent(mcpc):
    c = client(mcpc, {'alpha'})
    c.enable('beta')
    assert c.enable('alpha,beta')['result'] == {'tools': ['alpha', 'beta']}

def test_disable_of_inactive_tool_is_noop(mcpc):
    c = client(mcpc, {'alpha'})
    assert c.disable('beta')['result'] == {'tools': ['alpha']}

def test_ids_are_trimmed_and_empty_parts_ignored(mcpc):
    c = client(mcpc, {'alpha'})
    assert c.enable(' beta , ,gamma,')['result'] == {'tools': ['alpha', 'beta', 'gamma']}

def test_disable_from_all_alias(mcpc):
    c = client(mcpc, {'all'})
    assert c.disable('beta')['result'] == {'tools': ['alpha', 'gamma']}
    assert c.names() == ['alpha', 'gamma']

def test_enable_all_alias(mcpc):
    c = client(mcpc, {'alpha'})
    assert c.enable('all')['result'] == {'tools': ['alpha', 'beta', 'gamma']}

def test_none_placeholder_is_dropped_on_enable(mcpc):
    c = client(mcpc, {'None'})
    assert c.names() == []
    assert c.enable('beta')['result'] == {'tools': ['beta']}
    assert c.names() == ['beta']

def test_none_placeholder_is_dropped_on_disable(mcpc):
    c = client(mcpc, {'None'})
    assert c.disable('alpha')['result'] == {'tools': []}

def test_disabled_tool_cannot_be_called(mcpc):
    c = client(mcpc, {'alpha', 'beta'})
    c.disable('beta')
    response = c.rpc('tools/call', {'name': 'beta', 'arguments': {'reason': 'test'}})
    assert response['error']['code'] == errors.INVALID_PARAMS

def test_sessions_are_isolated(mcpc):
    a = client(mcpc, {'alpha'})
    b = client(mcpc, {'alpha'})
    a.enable('beta')
    assert a.names() == ['alpha', 'beta']
    assert b.names() == ['alpha']

def test_unknown_id_is_rejected_and_changes_nothing(mcpc):
    c = client(mcpc, {'alpha'})
    for method in (c.enable, c.disable):
        error = method('beta,missing')['error']
        assert error['code'] == errors.INVALID_PARAMS
        assert error['data'] == {'ids': ['missing']}
    assert c.names() == ['alpha']

@pytest.mark.parametrize('params', [{}, {'ids': ''}, {'ids': ' , '}, {'ids': ['alpha']}, {'ids': None}])
def test_invalid_ids_parameter(mcpc, params):
    c = client(mcpc, {'alpha'})
    for method in ('tools/enable', 'tools/disable'):
        assert c.rpc(method, params)['error']['code'] == errors.INVALID_PARAMS
    assert c.names() == ['alpha']

def test_requires_initialized_session(mcpc):
    sid = mcpc.open_session(tools={'alpha'})
    request = urllib.request.Request(mcpc.url,
                                     json.dumps({'jsonrpc': '2.0',
                                                 'id': 1,
                                                 'method': 'tools/enable',
                                                 'params': {'ids': 'beta'}}).encode(),
                                     {'Content-Type': 'application/json',
                                         'Accept': 'application/json, text/event-stream',
                                         'X-MCPC-SESSION-ID': sid})
    with urllib.request.urlopen(request, timeout=20) as response:
        body = json.loads(response.read().decode())
    assert body['error']['code'] == errors.NOT_INITIALIZED