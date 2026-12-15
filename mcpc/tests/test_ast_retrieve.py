from __future__ import annotations
from xy.ai.mcpc.server.session import Session
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.tool_registry import ToolRegistry

def _write_sample(tmp_path) -> str:
    path = tmp_path / 'sample.py'
    path.write_text('def f():\n    return "needle"\n')
    return str(path)

def _retrieve(registry: ToolRegistry, arguments: dict):
    tool = registry.get('ast_retrieve')
    assert tool is not None
    session = Session(id='retrieve')
    session.enabled_tools.add('ast_retrieve')
    return tool.handler(ToolContext(session=session, arguments=arguments, registry=registry))

def test_schema_has_all_sections(registry: ToolRegistry):
    tool = registry.get('ast_retrieve')
    assert tool is not None
    "# The registry adds a generic 'reason' property to every tool schema."
    assert set(tool.input_schema['properties']) - {'reason'} == {'search', 'outline', 'find', 'read'}

def test_empty_call_fails(registry: ToolRegistry):
    assert _retrieve(registry, {}).is_error

def test_outline_and_find_in_one_call(registry: ToolRegistry, tmp_path):
    path = _write_sample(tmp_path)
    result = _retrieve(registry, {'outline': [path], 'find': [{'paths': [path], 'text': 'needle'}]})
    assert not result.is_error
    content = result.structured_content
    assert set(content) == {'outline', 'find'}
    assert content['outline']['results']
    assert content['find']['results']

def test_search_returns_node_ids_and_read_uses_them(registry: ToolRegistry, tmp_path):
    path = _write_sample(tmp_path)
    search_item = {'directory': [str(tmp_path)], 'pattern': 'needle', 'file_include_mask': ['*.py'], 'intent': 'edit'}
    first = _retrieve(registry, {'search': [search_item]})
    assert not first.is_error
    entry = first.structured_content['search']['results'][0]['matches'][0]
    node_id = entry['nodes'][0]['id']
    assert node_id
    second = _retrieve(registry, {'read': [{'path': path, 'ids': [node_id]}]})
    assert not second.is_error
    assert 'needle' in str(second.structured_content['read'])

def test_multiple_find_queries_are_merged(registry: ToolRegistry, tmp_path):
    path = _write_sample(tmp_path)
    result = _retrieve(registry, {'find': [{'paths': [path], 'text': 'needle'}, {'paths': [path], 'name': 'f'}]})
    assert not result.is_error
    assert len(result.structured_content['find']['results']) == 2

def test_find_reports_no_match_per_file(registry: ToolRegistry, tmp_path):
    match = _write_sample(tmp_path)
    no_match = tmp_path / 'other.py'
    no_match.write_text('def g():\n    pass\n')
    result = _retrieve(registry, {'find': [{'paths': [str(no_match), match], 'name': 'f'}]})
    assert not result.is_error
    empty, found = result.structured_content['find']['results']
    assert empty == {'path': str(no_match), 'nodes': 'no match'}
    assert found['path'] == match
    assert isinstance(found['nodes'], list) and len(found['nodes']) == 1

def test_find_keeps_results_across_missing_paths_and_queries(registry: ToolRegistry, tmp_path):
    path = _write_sample(tmp_path)
    without_extension = str(tmp_path / 'sample')
    missing = str(tmp_path / 'missing.py')
    also_missing = str(tmp_path / 'also_missing.py')
    result = _retrieve(registry, {'find': [{'paths': [path], 'text': 'needle'}, {'paths': [
                       missing, without_extension, also_missing], 'name': 'f'}, {'paths': [path], 'name': 'f'}]})
    assert not result.is_error
    assert not result.auto_approve
    found = result.structured_content['find']
    assert [entry['path'] for entry in found['results']] == [path, without_extension, path]
    assert all((entry['nodes'] for entry in found['results']))
    assert found['errors'] == [{'path': missing, 'error': f'File not found: {missing}'},
                               {'path': also_missing, 'error': f'File not found: {also_missing}'}]

def test_find_rejects_oversized_log_node_without_losing_other_results(registry: ToolRegistry, tmp_path):
    at_limit = tmp_path / 'at-limit.log'
    oversized = tmp_path / 'oversized.log'
    source = 'x' * 99 + '\n'
    source *= 150
    at_limit.write_text(source, encoding='utf-8')
    oversized.write_text(source + '\n' * 10 + 'x', encoding='utf-8')
    result = _retrieve(registry, {'find': [{'paths': [str(oversized)], 'lineno': 1,
                       'end_lineno': 160}, {'paths': [str(at_limit)], 'lineno': 1}]})
    assert not result.is_error
    assert not result.auto_approve
    found = result.structured_content['find']
    assert [entry['path'] for entry in found['results']] == [str(at_limit)]
    assert found['results'][0]['nodes'][0]['code'] == source
    error, = found['errors']
    assert error['path'] == str(oversized)
    assert "Node 'file'" in error['error']
    assert '15000' in error['error']
    assert 'use search' in error['error']

def test_read_rejects_oversized_text_file_without_losing_other_results(registry: ToolRegistry, tmp_path):
    oversized = tmp_path / 'architecture.txt'
    oversized.write_text('x' * 2000000, encoding='utf-8')
    at_limit = tmp_path / 'at-limit.txt'
    source = 'x' * 14999 + '\n'
    at_limit.write_text(source, encoding='utf-8')
    result = _retrieve(registry, {'read': [{'path': str(oversized), 'ids': [
                       'file']}, {'path': str(at_limit), 'ids': ['file']}]})
    assert not result.is_error
    read = result.structured_content['read']
    assert [entry['path'] for entry in read['results']] == [str(at_limit)]
    node, = read['results'][0]['nodes']
    assert node['id'] == 'file'
    assert node['code'] == source
    error, = read['errors']
    assert error['path'] == str(oversized)
    assert "Node 'file' has 2000000 source characters." in error['error']
    assert 'ast_read allows at most 15000 per node.' in error['error']
    assert 'use search' in error['error']

def test_read_rejects_oversized_child_of_expanded_node(registry: ToolRegistry, tmp_path):
    path = tmp_path / 'nested.py'
    path.write_text(f'class Container:\n    def large(self):\n        return {'x' * 15000!r}\n', encoding='utf-8')
    result = _retrieve(registry, {'read': [{'path': str(path), 'ids': ['Container']}]})
    assert not result.is_error
    read = result.structured_content['read']
    assert 'results' not in read
    error, = read['errors']
    assert error['path'] == str(path)
    assert "Node 'Container.large'" in error['error']
    assert 'ast_read allows at most 15000 per node.' in error['error']

def test_find_keeps_results_across_invalid_queries(registry: ToolRegistry, tmp_path):
    path = _write_sample(tmp_path)
    result = _retrieve(registry, {'find': [{'paths': [path], 'name': 'f'}, {'paths': [path], 'regexp': '['}, {
                       'paths': [path], 'node_type': '('}, {'paths': [path], 'text': 'needle'}]})
    assert not result.is_error
    assert not result.auto_approve
    found = result.structured_content['find']
    assert len(found['results']) == 2
    assert [entry['index'] for entry in found['errors']] == [1, 2]
    assert all((entry['error'].startswith('Invalid regexp:') for entry in found['errors']))

def test_missing_files_use_item_errors_even_without_results(registry: ToolRegistry, tmp_path):
    missing = str(tmp_path / 'missing.py')
    result = _retrieve(registry, {'outline': [missing], 'find': [
                       {'paths': [missing]}], 'read': [{'path': missing, 'ids': ['f']}]})
    assert not result.is_error
    assert not result.auto_approve
    for section in ('outline', 'find', 'read'):
        assert result.structured_content[section] == {'errors': [
            {'path': missing, 'error': f'File not found: {missing}'}]}

def test_failing_section_does_not_abort_others(registry: ToolRegistry, tmp_path):
    path = _write_sample(tmp_path)
    result = _retrieve(registry, {'outline': [path], 'search': [
                       {'directory': [str(tmp_path)], 'pattern': 'needle', 'intent': 'bogus'}]})
    assert 'outline' in result.structured_content
    assert 'search' in result.structured_content