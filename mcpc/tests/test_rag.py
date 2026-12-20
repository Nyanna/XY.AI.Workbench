import json
from pathlib import Path
from typing import Any
from unittest.mock import Mock
import pytest
from xy.ai.mcpc.server import errors
from xy.ai.mcpc.server.mcp_protocol import _validate_arguments
from xy.ai.mcpc.server.session import Session
from xy.ai.mcpc.tools.rag._process import RagProcess
from xy.ai.mcpc.tools.rag.openapi.QueryClientImpl import QueryClientImpl
from xy.ai.mcpc.tools.rag.openapi.response.query.QueryResponse import QueryResponse
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.tool_registry import ToolRegistry

@pytest.fixture
def xyrag(monkeypatch: pytest.MonkeyPatch) -> Mock:
    backend = Mock()
    monkeypatch.setattr(RagProcess, 'base_url', lambda self: 'http://127.0.0.1:1')
    monkeypatch.setattr(QueryClientImpl, 'runQuery', backend)
    return backend

def _response(*results: dict[str, Any], layers: tuple[dict[str, Any], ...]=()) -> QueryResponse:
    body = json.dumps({'results': results, 'layers': layers})
    return QueryResponse.from_response(body, 200, 'application/json')

def _call(registry: ToolRegistry, *items: dict[str, Any], enabled_tools: tuple[str, ...]=()) -> dict[str, Any]:
    tool = registry.get('rag')
    assert tool is not None
    session = Session(id='rag-test', enabled_tools={'rag', *enabled_tools})
    arguments = {'items': list(items), 'reason': 'Search the test project.'}
    _validate_arguments(tool.input_schema, arguments)
    result = tool.handler(ToolContext(session=session, arguments=arguments, registry=registry)).to_dict()
    assert not result.get('isError'), result
    return result['structuredContent']

def test_rag_forwards_search_options_without_echoing_them(registry: ToolRegistry, tmp_path: Path, xyrag: Mock) -> None:
    boundary = 'a' * 300
    lines = {'1': boundary, '2': '', '3': 'short match'}
    xyrag.return_value = _response({'File': 'docs/forecast.md', 'Lines': lines, 'ResidentScore': 0.83})
    root = str(tmp_path)
    content = _call(registry, {'root': root, 'query': 'forecast', 'semantic_query': 'weather today', 'include': [
                    'docs/**/*.md'], 'exclude': ['archive/**'], 'max_results': 5, 'precision': 127})
    xyrag.assert_called_once()
    assert xyrag.call_args.args[0].node == {
        'root': str(
            tmp_path.resolve()),
        'json': {
            'query': 'forecast',
            'semanticQuery': 'weather today'},
        'include': ['docs/**/*.md'],
        'exclude': ['archive/**'],
        'maxResults': 5,
        'precision': 127}
    assert content == {'results': [{'root': root, 'results': [{'File': 'docs/forecast.md', 'Lines': lines}]}]}

def test_rag_diagnostics_are_per_item_and_do_not_hide_warnings(registry: ToolRegistry, tmp_path: Path, xyrag: Mock) -> None:
    layers = ({'layer_id': 'resident', 'detail': {'error': 'Index unavailable'}},
              {'layer_id': 'lexical', 'aborted': True})
    xyrag.return_value = _response(layers=layers)
    item = {'root': str(tmp_path), 'semantic_query': 'weather'}
    content = _call(registry, item, {**item, 'diagnostics': False}, {**item, 'diagnostics': True})
    row = {
        'root': item['root'],
        'results': [],
        'warnings': [
            'resident: Index unavailable',
            'lexical stopped before completing the search.']}
    assert content == {'results': [row, row, {**row, 'layers': list(layers)}]}
    assert xyrag.call_count == 3
    assert all((call.args[0].node == {'root': str(tmp_path.resolve()), 'json': {
               'semanticQuery': 'weather'}} for call in xyrag.call_args_list))

@pytest.mark.parametrize('enabled_tools', [(), ('ast_read',), ('ast_read', 'read_file')], ids=['plain', 'nodes', 'nodes-with-line-numbers'])
def test_rag_truncates_long_matches_in_the_middle(registry: ToolRegistry, tmp_path: Path, xyrag: Mock, enabled_tools: tuple[str, ...]) -> None:
    head = 'return "start \t end'.ljust(150, 'a')
    raw_head = head.replace(' \t ', '   \t\t   ')
    tail = '"'.rjust(150, 'z')
    long_line = f'    {raw_head}REMOVE THIS MIDDLE{tail} \t'
    expected = f'{head}…{tail}'
    (tmp_path / 'sample.py').write_text(f'def sample():\n{long_line}\n', encoding='utf-8')
    xyrag.return_value = _response({'File': 'sample.py', 'Lines': {'2': long_line}})
    content = _call(registry, {'root': str(tmp_path), 'query': 'sample'}, enabled_tools=enabled_tools)
    [entry] = content['results'][0]['results']
    if not enabled_tools:
        assert entry == {'File': 'sample.py', 'Lines': {'2': expected}}
    else:
        assert 'Lines' not in entry
        [node] = entry['nodes']
        assert node['id']
        match = {'lineno': 2, 'match': expected} if 'read_file' in enabled_tools else expected
        assert node['matches'] == [match]

@pytest.mark.parametrize(('field', 'value'), [('directory', 'docs'), ('mode', 'parallel'), ('diagnostics', 'true')])
def test_rag_schema_rejects_removed_fields_and_non_boolean_diagnostics(registry: ToolRegistry, tmp_path: Path, field: str, value: str) -> None:
    tool = registry.get('rag')
    assert tool is not None
    arguments = {'items': [{'root': str(tmp_path), 'query': 'weather', field: value}],
                 'reason': 'Search the test project.'}
    with pytest.raises(errors.JsonRpcError) as exc_info:
        _validate_arguments(tool.input_schema, arguments)
    assert field in exc_info.value.message

def test_rag_keeps_successes_when_one_item_fails(registry: ToolRegistry, tmp_path: Path, xyrag: Mock) -> None:
    xyrag.side_effect = [OSError('Connection closed'), _response()]
    root = str(tmp_path)
    content = _call(registry, {'root': root, 'query': 'first', 'max_results': 5}, {'root': root, 'query': 'second'})
    assert content == {'results': [{'root': root, 'results': []}], 'errors': [
        {'root': root, 'error': 'xyrag request failed: Connection closed'}]}

def test_rag_filters_ignored_and_outside_matches(registry: ToolRegistry, tmp_path: Path, xyrag: Mock) -> None:
    (tmp_path / '.mcpcignore').write_text('*.md\n!private.md\n', encoding='utf-8')
    visible = {'File': 'public.md', 'Lines': {'1': 'visible match'}}
    xyrag.return_value = _response(visible, {'File': 'private.md'}, {'File': '../outside.md'})
    content = _call(registry, {'root': str(tmp_path), 'query': 'match'})
    assert content['results'][0]['results'] == [visible]