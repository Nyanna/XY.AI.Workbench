"""Tests for the multi-engine ``ast_*`` tool family.

Covers engine selection by file extension, the Python (``ast``) engine, the
generic tree-sitter engine, engine-independent node addressing (by id and by
type/name), and reuse/invalidation of the shared parse cache.
"""
from __future__ import annotations
import sys
from pathlib import Path
import pytest
'# Make the ``src`` layout importable without requiring an editable install.'
_SRC = Path(__file__).resolve().parents[1] / 'src'
if _SRC.is_dir() and str(_SRC) not in sys.path:
    sys.path.insert(0, str(_SRC))
'# noqa: E402'
from xy.ai.mcpc.tools.ast import core
'# noqa: E402'
from xy.ai.mcpc.tools.ast.create import CreateFileItem, ast_create
'# noqa: E402'
from xy.ai.mcpc.tools.ast.delete import DeleteItem, ast_delete
'# noqa: E402'
from xy.ai.mcpc.tools.ast.edit_marks import EditMarksItem, ast_edit_marks
'# noqa: E402'
from xy.ai.mcpc.tools.ast.find import ast_find
'# noqa: E402'
from xy.ai.mcpc.tools.ast.insert import InsertItem, ast_insert
'# noqa: E402'
from xy.ai.mcpc.tools.ast.outline import ast_outline
'# noqa: E402'
from xy.ai.mcpc.tools.ast.read import ReadItem, ast_read
'# noqa: E402'
from xy.ai.mcpc.tools.ast.replace import ReplaceItem, ast_replace
'# noqa: E402'
from xy.ai.mcpc.tools.ast.validate import ast_validate
from xy.ai.mcpc.server.session import Session
from xy.ai.mcpc.tools.ast.edit import EditTool
from xy.ai.mcpc.tools.tool_context import ToolContext
PY_SOURCE = 'import os\n\nclass A:\n    def foo(self):\n        x = 1\n        return x\n\ndef bar():\n    return 2\n'
JSON_SOURCE = '{\n  "name": "demo",\n  "deps": {\n    "a": 1,\n    "b": 2\n  }\n}\n'

@pytest.fixture
def py_file(tmp_path: Path) -> str:
    path = tmp_path / 'm.py'
    path.write_text(PY_SOURCE, encoding='utf-8')
    return str(path)

@pytest.fixture
def json_file(tmp_path: Path) -> str:
    path = tmp_path / 'c.json'
    path.write_text(JSON_SOURCE, encoding='utf-8')
    return str(path)
'# --------------------------------------------------------------------------- #'
'# Engine selection'
'# --------------------------------------------------------------------------- #'

def test_engine_selection_by_extension(tmp_path: Path):
    assert core.engine_for_path(tmp_path / 'x.py').name == 'python'
    assert core.engine_for_path(tmp_path / 'x.pyi').name == 'python'
    assert core.engine_for_path(tmp_path / 'x.json').name == 'tree-sitter:json'
    assert core.engine_for_path(tmp_path / 'x.yaml').name == 'tree-sitter:yaml'

def test_engine_selection_unsupported_extension(tmp_path: Path):
    """Unknown extensions no longer raise; they fall back to the whole-file
    plain-text engine."""
    engine = core.engine_for_path(tmp_path / 'x.unknownext')
    assert engine.name == 'text'

def test_snippet_defaults_to_python():
    tree = core.parse_source('def f():\n    return 1\n')
    assert tree.engine is core.python.ENGINE
'# --------------------------------------------------------------------------- #'
'# Python engine'
'# --------------------------------------------------------------------------- #'

def test_python_outline(py_file):
    nodes = ast_outline(paths=[py_file]).results[0].nodes
    ids = [n.id for n in nodes]
    assert 'A' in ids
    assert 'bar' in ids
    cls = next((n for n in nodes if n.id == 'A'))
    assert any((c.id == 'A.foo' for c in cls.children))

def test_python_find_by_name_and_type(py_file):
    hits = ast_find(paths=[py_file], name='bar', node_type='FunctionDef').files[0].nodes
    assert [h.id for h in hits] == ['bar']

def test_python_read_returns_source(py_file):
    result = ast_read(items=[ReadItem(path=py_file, ids=['A.foo'])])
    assert not result.errors
    node = result.results[0].nodes[0]
    assert node.code is not None
    assert 'return x' in node.code

def test_python_full_crud_roundtrip(py_file):
    ast_replace(items=[ReplaceItem(path=py_file, source='def bar():\n    return 42', id='bar')])
    ast_edit_marks(
        items=[
            EditMarksItem(
                path=py_file,
                start_marker='x = 1',
                end_marker='return x',
                content='return 99',
                id='A.foo')])
    ast_insert(items=[InsertItem(path=py_file, source='z = 5', id='bar', position='after')])
    import_id = ast_find(paths=[py_file], node_type='imports').files[0].nodes[0].id
    ast_delete(items=[DeleteItem(path=py_file, id=import_id)])
    assert ast_validate([py_file]).all_ok
    text = Path(py_file).read_text()
    assert 'return 42' in text
    assert 'return 99' in text
    assert 'z = 5' in text
    assert 'import os' not in text

def test_ast_edit_empty_replace_deletes_node_with_imports(py_file: str) -> None:
    result = EditTool().handle(ToolContext(session=Session(id='ast-edit-empty-replace'),
                                           arguments={'replace': [{'path': py_file,
                                                                   'id': 'A.foo',
                                                                   'source': '',
                                                                   'removeImport': ['import os']},
                                                                  {'path': py_file,
                                                                   'id': 'bar',
                                                                   'source': 'def renamed():\n    return 42'}]}))
    assert not result.is_error
    assert result.structured_content is not None
    assert result.structured_content.keys() == {'replace'}
    replaced = result.structured_content['replace']
    assert 'errors' not in replaced
    deleted, renamed = replaced['results']
    assert deleted == {'path': py_file, 'id': 'A.foo', 'imports': {'removed': ['import os']}}
    assert renamed['id'] == 'bar'
    assert renamed['new_id'] == 'renamed'
    text = Path(py_file).read_text(encoding='utf-8')
    assert 'class A:\n    pass' in text
    assert 'def foo' not in text
    assert 'import os' not in text
    assert 'def renamed' in text
    assert ast_validate([py_file]).all_ok

@pytest.mark.parametrize('node_id', [None, 'no-such-node'])
def test_empty_replace_requires_a_matching_node(py_file: str, node_id: str | None) -> None:
    result = ast_replace([ReplaceItem(path=py_file, id=node_id, source='')])
    assert not result.results
    assert len(result.errors) == 1
    assert result.errors[0].id == node_id
    assert Path(py_file).read_text(encoding='utf-8') == PY_SOURCE

def test_whitespace_only_replace_is_not_a_delete(tmp_path: Path) -> None:
    path = tmp_path / 'x.unknownext'
    path.write_text('original text', encoding='utf-8')
    node_id = core.locate_all(core.get_cache().get_tree(path))[0].node_id
    result = ast_replace([ReplaceItem(path=str(path), id=node_id, source=' \n')])
    assert not result.errors
    assert path.read_text(encoding='utf-8') == ' \n'
'# --------------------------------------------------------------------------- #'
'# Generic tree-sitter engine'
'# --------------------------------------------------------------------------- #'

def test_generic_uses_treesitter_engine(json_file):
    _, tree = core.load(json_file)
    assert tree.engine.name == 'tree-sitter:json'

def test_generic_qualified_names(json_file):
    _, tree = core.load(json_file)
    locs = core.locate_all(tree)
    assert locs[0].node_type == 'object'
    assert not locs[0].expandable, 'small documents collapse into a single leaf'

def test_generic_replace_by_qualified_name(json_file):
    _, tree = core.load(json_file)
    obj_id = core.locate_all(tree)[0].node_id
    ast_replace(items=[ReplaceItem(path=json_file, source='{"a": 111}', id=obj_id)])
    assert '"a": 111' in Path(json_file).read_text()
    assert ast_validate([json_file]).all_ok

def test_generic_edit_between_markers(json_file):
    _, tree = core.load(json_file)
    obj_id = core.locate_all(tree)[0].node_id
    ast_edit_marks(
        items=[
            EditMarksItem(
                path=json_file,
                start_marker='"a": 1',
                end_marker='"b": 2',
                content='"a": 10,\n    "b": 20',
                id=obj_id)])
    text = Path(json_file).read_text()
    assert '"a": 10' in text and '"b": 20' in text
    assert ast_validate([json_file]).all_ok

def test_generic_validate_reports_error(tmp_path: Path):
    bad = tmp_path / 'bad.json'
    bad.write_text('{"a": }\n', encoding='utf-8')
    check = ast_validate([str(bad)]).files[0]
    assert not check.ok
    assert check.error
'# --------------------------------------------------------------------------- #'
'# Engine-independent node addressing'
'# --------------------------------------------------------------------------- #'

def test_addressing_by_id_matches_located_node(json_file):
    _, tree = core.load(json_file)
    target = core.locate_all(tree)[0]
    by_id = ast_find(paths=[json_file], id=target.node_id).files[0].nodes
    assert len(by_id) == 1
    assert by_id[0].id == target.node_id

def test_addressing_by_id_is_parser_agnostic(py_file):
    _, tree = core.load(py_file)
    target = next((loc for loc in core.locate_all(tree) if loc.node_id == 'bar'))
    hits = ast_find(paths=[py_file], id=target.node_id).files[0].nodes
    assert hits and hits[0].id == 'bar'

def test_list_filters_by_type(py_file):
    result = ast_find(paths=[py_file], node_type='FunctionDef').files[0].nodes
    assert len(result) >= 1
    assert all((n.type == 'FunctionDef' for n in result))
'# --------------------------------------------------------------------------- #'
'# Cache reuse'
'# --------------------------------------------------------------------------- #'

def test_cache_returns_same_tree_until_changed(py_file):
    path = Path(py_file)
    first = core.get_cache().get_tree(path)
    assert core.get_cache().get_tree(path) is first
    core.get_cache().invalidate(path)
    assert core.get_cache().get_tree(path) is not first

def test_cache_is_shared_across_engines(py_file, json_file):
    _, py_tree = core.load(py_file)
    _, json_tree = core.load(json_file)
    assert py_tree.engine.name == 'python'
    assert json_tree.engine.name == 'tree-sitter:json'
    '# Same cache instance serves both.'
    assert core.get_cache().get_tree(Path(py_file)) is py_tree
    assert core.get_cache().get_tree(Path(json_file)) is json_tree
'# --------------------------------------------------------------------------- #'
'# create across engines'
'# --------------------------------------------------------------------------- #'

def test_create_file_typescript(tmp_path: Path):
    ts = tmp_path / 'app.ts'
    ast_create(
        items=[
            CreateFileItem(
                path=str(ts),
                source='function greet(name: string): string {\n  return name;\n}\n')])
    hits = ast_find(paths=[str(ts)], node_type='function_declaration').files[0].nodes
    assert hits and hits[0].id == 'greet'
    assert ast_validate([str(ts)]).all_ok