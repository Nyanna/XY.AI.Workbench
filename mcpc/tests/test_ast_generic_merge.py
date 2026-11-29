"""Sibling merge of the generic tree-sitter engines (flat statement lists, Bash)."""
from __future__ import annotations
import sys
from pathlib import Path
SRC = Path(__file__).resolve().parents[1] / 'src'
if str(SRC) not in sys.path:
    sys.path.insert(0, str(SRC))
'# noqa: E402'
from xy.ai.mcpc.tools.ast.generic import BashEngine, GenericEngine, get_engine
STEP = '  echo "a reasonably long line of a function body to exceed the leaf budget"\n'
SCRIPT = '#!/usr/bin/env bash\nset -euo pipefail\n\n' + ''.join((f'VAR_{i}="{'x' * 60}"\n' for i in range(
    30))) + '\nhelper() {\n  echo hi\n}\n\nif [ -n "$VAR_1" ]; then\n  echo yes\nelse\n  echo no\nfi\n\necho done\n'

def _locate(engine, source: str):
    tree = engine.parse(source, None)
    return (tree, engine.locate_all(tree))

def test_bash_has_dedicated_engine():
    engine = get_engine('bash')
    assert isinstance(engine, BashEngine)
    assert engine.name == 'tree-sitter:bash'

def test_bash_merges_statements_but_keeps_definitions_and_compounds():
    _, locs = _locate(get_engine('bash'), SCRIPT)
    kinds = [loc.node_type for loc in locs]
    assert 'function_definition' in kinds and 'if_statement' in kinds
    assert [loc.node_id for loc in locs if loc.node_type == 'function_definition'] == ['helper']
    runs = [loc for loc in locs if loc.node_type == 'statements']
    assert runs and all((not loc.expandable and loc.name is None for loc in runs))
    assert len(locs) < 12, 'one address per line before the merge'

def test_bash_runs_split_at_blank_lines_and_budget():
    _, locs = _locate(get_engine('bash'), SCRIPT)
    first, second = (locs[0], locs[1])
    assert (first.lineno, first.end_lineno) == (1, 2), 'blank line ends the first run'
    assert second.lineno == 4
    assert second.end_lineno < 33, 'the 30 assignments exceed the budget, so they split'

def test_bash_nodes_do_not_overlap_and_ids_are_unique():
    _, locs = _locate(get_engine('bash'), SCRIPT)
    ids = [loc.node_id for loc in locs]
    assert len(ids) == len(set(ids))
    top = [loc for loc in locs if '.' not in loc.node_id]
    for before, after in zip(top, top[1:]):
        assert before.end_lineno < after.lineno

def test_bash_small_file_is_a_single_node():
    _, locs = _locate(get_engine('bash'), '#!/bin/bash\nset -e\nX=1\necho "$X"\n')
    assert len(locs) == 1
    assert locs[0].node_type == 'program' and (not locs[0].expandable)

def test_bash_replace_run_splices_exact_range():
    engine = get_engine('bash')
    tree, locs = _locate(engine, SCRIPT)
    run = locs[0]
    engine.replace(run, '#!/usr/bin/env bash\nset -e')
    assert tree.source.startswith('#!/usr/bin/env bash\nset -e\n\nVAR_0=')
    assert engine.validate(tree.source) is None

def test_bash_large_function_merges_its_body():
    source = 'A=1\n\nbig() {\n' + STEP * 40 + '}\n\necho end\n'
    _, locs = _locate(get_engine('bash'), source)
    ids = {loc.node_id: loc for loc in locs}
    assert ids['big'].expandable
    body_runs = [loc for loc in locs if loc.node_id.startswith('big.') and loc.node_type == 'statements']
    assert 1 <= len(body_runs) <= 4, 'body is merged, not one node per line'

def test_bash_if_condition_is_not_merged_into_its_body():
    source = 'if [ -n "$A" ]; then\n' + STEP * 40 + 'fi\n'
    _, locs = _locate(get_engine('bash'), source)
    condition = [loc for loc in locs if loc.node_type == 'test_command']
    assert len(condition) == 1 and condition[0].lineno == 1
    assert all((loc.lineno > 1 for loc in locs if loc.node_type == 'statements'))

def test_bash_heredoc_and_continuation_stay_whole():
    source = 'A=1\ncat <<EOF > out.txt\nline $A\nEOF\ncmd one \\\n  two\nB=2\n'
    tree, locs = _locate(get_engine('bash'), source)
    assert len(locs) == 1
    assert get_engine('bash').node_code(locs[0].node).rstrip('\n') == source.rstrip('\n')

def test_generic_flat_languages_merge_top_level():
    source = 'local a = 1\nlocal b = 2\n\nfunction f()\n  return 1\nend\n\nlocal c = 3\n' + '-- pad\n' * 300
    _, locs = _locate(get_engine('lua'), source)
    assert isinstance(get_engine('lua'), GenericEngine)
    assert any((loc.node_type == 'statements' for loc in locs))
    assert any((loc.node_type == 'function_declaration' for loc in locs))
    assert len(locs) < 12

def test_generic_small_file_with_several_top_level_nodes_is_one_node():
    _, locs = _locate(get_engine('go'), 'package main\n\nimport "fmt"\n\nfunc main() {\n\tfmt.Println(1)\n}\n')
    assert len(locs) == 1 and locs[0].node_type == 'source_file'

def test_generic_single_child_documents_are_unchanged():
    _, locs = _locate(get_engine('json'), '{"a": 1, "b": 2}')
    assert [loc.node_type for loc in locs] == ['object']

def test_generic_keeps_keyed_entries_addressable():
    big = ''.join((f'key_{i} = "{'v' * 40}"\n' for i in range(60)))
    _, locs = _locate(get_engine('toml'), big)
    assert [loc.node_type for loc in locs] == ['pair'] * 60, 'keyed entries are never merged into runs'