from pathlib import Path
from typing import Any
from xy.ai.mcpc.server.session import Session
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.tool_registry import ToolRegistry

def _call(registry: ToolRegistry, session: Session, name: str, items: list[dict[str, Any]]) -> list[dict[str, Any]]:
    tool = registry.get(name)
    assert tool is not None
    result = tool.handler(ToolContext(session=session, arguments={'items': items}, registry=registry)).to_dict()
    assert not result.get('isError'), result
    payload = result['structuredContent']
    assert not payload.get('errors'), payload
    return payload['results']

def test_read_file_enables_search_line_numbers_for_location_intents(registry: ToolRegistry, tmp_path: Path) -> None:
    path = tmp_path / 'sample.txt'
    path.write_text('first\nsecond\n  needle\nfourth\nfifth\n', encoding='utf-8')
    session = Session(id='search-read-lines', enabled_tools={'search'})
    item = {'directory': [str(tmp_path)], 'pattern': 'needle', 'file_include_mask': ['*.txt']}
    intents = ('retrieve_context', 'locate_for_edit', 'locate_error', 'edit')
    location_items = [{**item, 'intent': intent} for intent in intents]
    plain = [{'path': path.name, 'matches': ['needle']}]
    before = _call(registry, session, 'search', [location_items[0]])
    assert before[0]['matches'] == plain
    session.enabled_tools.add('read_file')
    '# Activation is enough: read_file has not been called yet.'
    after = _call(registry, session, 'search', [*location_items, item])
    located = [{'path': path.name, 'matches': [{'lineno': 3, 'match': 'needle'}]}]
    assert [entry['matches'] for entry in after] == [located] * len(intents) + [plain]
    file_match = after[0]['matches'][0]
    lineno = file_match['matches'][0]['lineno']
    [read_result] = _call(registry, session, 'read_file', [{'path': str(
        tmp_path / file_match['path']), 'min_line': lineno, 'max_line': lineno}])
    assert read_result['content'] == '  needle\n'