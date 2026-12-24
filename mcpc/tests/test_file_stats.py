"""Regression tests for standalone and embedded file statistics."""
from datetime import datetime, timezone
from hashlib import sha256
from pathlib import Path
import tempfile
import pytest
from xy.ai.mcpc.server import errors
from xy.ai.mcpc.server.mcp_protocol import _validate_arguments
from xy.ai.mcpc.server.session import Session
from xy.ai.mcpc.tools.file_stats import FileStatsTool, compute_file_stats
from xy.ai.mcpc.tools.persist import Document, persist_result
from xy.ai.mcpc.tools.process import ProcessResult, pack_process_result
from xy.ai.mcpc.tools.tool_context import ToolContext

def _modified(path: Path) -> str:
    return datetime.fromtimestamp(path.stat().st_mtime, timezone.utc).isoformat()

def test_standalone_file_stats_supports_mixed_modes(tmp_path):
    path = tmp_path / 'sample.txt'
    content = 'café au lait\n\né\n'.encode('utf-8')
    path.write_bytes(content)
    tool = FileStatsTool()
    arguments = {'items': [{'path': str(path)}, {'path': str(path), 'mode': 'minimal'}, {
        'path': str(path), 'mode': 'full'}]}
    _validate_arguments(tool.input_schema, arguments)
    result = tool.handle(ToolContext(session=Session(id='file-stats'), arguments=arguments))
    assert not result.is_error
    default, minimal, full = result.structured_content['results']
    assert minimal == {
        'path': str(
            path.resolve()),
        'size_bytes': len(content),
        'lines': 3,
        'words': 4,
        'modified': _modified(path),
        'words_per_line_avg': 1.33}
    for stats in (default, full):
        assert stats.keys() == minimal.keys() | {
            'complexity',
            'created',
            'accessed',
            'line_length_min',
            'line_length_max',
            'line_length_avg',
            'checksum'}
        assert {key: stats[key] for key in minimal} == minimal
        assert stats['checksum'] == sha256(content).hexdigest()
        assert (stats['line_length_min'], stats['line_length_max'], stats['line_length_avg']) == (0, 12, 4.33)

def test_file_stats_schema_rejects_unknown_mode():
    with pytest.raises(errors.JsonRpcError) as excinfo:
        _validate_arguments(FileStatsTool.input_schema, {'items': [{'path': '/tmp/sample.txt', 'mode': 'unknown'}]})
    assert 'items[0].mode' in excinfo.value.message

@pytest.mark.parametrize(('content', 'lines', 'words', 'avg'), [(b'', 0, 0, 0.0), (b'a\xff b\r\n\r\nc\n', 3, 3, 1.0)], ids=['empty', 'invalid-utf8'])
def test_minimal_file_stats_counts_original_bytes(tmp_path, content, lines, words, avg):
    path = tmp_path / 'sample.txt'
    path.write_bytes(content)
    assert compute_file_stats(
        path,
        mode='minimal').payload() == {
            'size_bytes': len(content),
            'lines': lines,
            'words': words,
            'modified': _modified(path),
        'words_per_line_avg': avg}

def test_spilled_stdout_and_stderr_use_minimal_file_stats(tmp_path, monkeypatch):
    monkeypatch.setattr(tempfile, 'tempdir', str(tmp_path))
    ctx = ToolContext(session=Session(id='file-stats-spill'), arguments={})
    stdout, stderr = ('eins zwei\ndrei\n', 'Fehler: ungültig\n')
    report = pack_process_result(ProcessResult(1, stdout, stderr), ctx, max_stream_chars=1, index=0).to_dict()
    for stream, text, lines, words, avg in (('stdout', stdout, 2, 3, 1.5), ('stderr', stderr, 1, 2, 2.0)):
        assert stream not in report
        path = Path(report[f'{stream}_file'])
        assert path.read_text(encoding='utf-8') == text
        assert report[f'{stream}_file_stats'] == {'size_bytes': len(text.encode(
            'utf-8')), 'lines': lines, 'words': words, 'modified': _modified(path), 'words_per_line_avg': avg}

def test_spill_disabled_context_returns_streams_inline(tmp_path, monkeypatch):
    monkeypatch.setattr(tempfile, 'tempdir', str(tmp_path))
    ctx = ToolContext(session=Session(id='spill-disabled'), arguments={}, spill_disabled=True)
    report = pack_process_result(
        ProcessResult(
            1,
            'eins zwei\n',
            'Fehler\n'),
        ctx,
        max_stream_chars=1,
        index=0).to_dict()
    assert report['stdout'] == 'eins zwei\n' and report['stderr'] == 'Fehler\n'
    assert not any((key.endswith('_file') for key in report))
    assert not list(tmp_path.iterdir())

def test_persisted_result_uses_minimal_file_stats(tmp_path):
    path = tmp_path / 'result.md'
    ctx = ToolContext(session=Session(id='file-stats-persist'), arguments={})
    result = persist_result([Document(name='Result', body='# Ergebnis\n\nZwei Wörter')], str(path), ctx, reason='test')
    assert not result.is_error
    file, = result.structured_content['files']
    assert file['path'] == str(path.resolve())
    text = path.read_text(encoding='utf-8')
    assert file['stats'] == {'size_bytes': len(path.read_bytes()), 'lines': len(text.splitlines()), 'words': len(
        text.split()), 'modified': _modified(path), 'words_per_line_avg': round(len(text.split()) / len(text.splitlines()), 2)}