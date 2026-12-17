from pathlib import Path
import pytest
from xy.ai.mcpc.server.mcp_protocol import _validate_arguments
from xy.ai.mcpc.server.session import Session
from xy.ai.mcpc.tools.read import ReadItem, ReadTool, read_file
from xy.ai.mcpc.tools.tool_context import ToolContext

@pytest.mark.parametrize(('content', 'limits', 'expected'), [('x\n' * 11, {'max_line': -10}, 'x\n' * 10), ('first\r\nsecond\r\nthird', {'max_line': -2}, 'second\r\nthird'), ('first\nsecond\n', {'max_line': -1}, 'second\n'), ('aé🙂z', {'max_char': -3}, 'é🙂z'), ('aé🙂z', {'max_char': -10}, 'aé🙂z'), ('first\nsecond', {'max_line': -10}, 'first\nsecond'), ('', {'max_char': -1}, ''), ('', {'max_line': -1}, ''), ('a\nb\nc\n', {'min_line': 3, 'max_line': -2}, 'c\n'), ('abcdef', {'min_char': 1, 'max_char': -2}, 'ef'), ('abcdef', {'start': 'ef', 'max_char': -3}, 'ef'), ('a\nb\nc\n', {'max_line': 1}, 'a\n'), ('aé🙂z', {'max_char': 2}, 'aé')])
def test_read_file_limits(tmp_path: Path, content: str, limits: dict, expected: str) -> None:
    path = tmp_path / 'sample.txt'
    path.write_bytes(content.encode('utf-8'))
    batch = read_file([ReadItem(path=str(path), **limits)])
    assert not batch.errors
    [result] = batch.results
    assert result.content == expected
    assert result.is_full_file == (expected == content)

@pytest.mark.parametrize(('limits', 'expected'), [({'max_line': -1}, 'é🙂\n'), ({'max_char': -2}, '🙂\n')])
def test_read_tool_accepts_negative_limits(tmp_path: Path, limits: dict[str, int], expected: str) -> None:
    path = tmp_path / 'sample.txt'
    path.write_bytes('first\né🙂\n'.encode('utf-8'))
    tool = ReadTool()
    arguments = {'items': [{'path': str(path), **limits}]}
    _validate_arguments(tool.input_schema, arguments)
    result = tool.handle(ToolContext(session=Session(id='read-tail'), arguments=arguments))
    assert not result.is_error
    assert not result.structured_content.get('errors')
    [item] = result.structured_content['results']
    assert item['content'] == expected