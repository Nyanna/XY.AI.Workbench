import os
from pathlib import Path
import pytest
import xy.ai.mcpc.tools.search as search_mod
from xy.ai.mcpc.tools.search import SearchItem, search

def _write(root: Path, name: str, text: str='needle\n') -> None:
    file = root / name
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(text)

def _found(directory: list[Path], pattern: str='needle', **kwargs) -> set[str]:
    batch = search([SearchItem(directory=[str(d) for d in directory], pattern=pattern, limit=50, **kwargs)])
    assert not batch.errors
    return {f'{m.directory}/{m.filename}' if m.directory else m.filename for r in batch.results for m in r.matches}

@pytest.fixture
def scanned(monkeypatch: pytest.MonkeyPatch) -> list[Path]:
    visited: list[Path] = []
    original = os.scandir

    def spy(path):
        visited.append(Path(path))
        return original(path)
    monkeypatch.setattr(search_mod.os, 'scandir', spy)
    return visited

def test_file_as_directory_searches_only_that_file(tmp_path: Path) -> None:
    _write(tmp_path, '.gitignore', 'a\nb\n')
    _write(tmp_path, 'other.txt', 'a\n')
    _write(tmp_path, 'sub/deep.txt', 'a\n')
    batch = search([SearchItem(directory=[str(tmp_path / '.gitignore')], pattern='.*', limit=50)])
    assert not batch.errors
    [result] = batch.results
    assert [(m.filename, [lm.match for lm in m.matches]) for m in result.matches] == [('.gitignore', ['a', 'b'])]

def test_mcpcignore_excluded_directory_is_not_entered(tmp_path: Path, scanned: list[Path]) -> None:
    (tmp_path / '.mcpcignore').write_text('*\n!heavy\n')
    _write(tmp_path, 'a.txt')
    _write(tmp_path, 'heavy/b.txt')
    _write(tmp_path, 'heavy/deep/c.txt')
    assert _found([tmp_path]) == {'a.txt'}
    assert not any((p.is_relative_to(tmp_path / 'heavy') for p in scanned))

def test_dir_exclude_mask_prunes_directory(tmp_path: Path, scanned: list[Path]) -> None:
    _write(tmp_path, 'a.txt')
    _write(tmp_path, 'target/debug/b.txt')
    assert _found([tmp_path], dir_exclude_mask=['target']) == {'a.txt'}
    assert not any((p.is_relative_to(tmp_path / 'target') for p in scanned))

def test_negated_dir_exclude_mask_disables_pruning(tmp_path: Path) -> None:
    _write(tmp_path, 'skip/c.txt')
    _write(tmp_path, 'skip/keep/e.txt')
    assert _found([tmp_path], dir_exclude_mask=['skip', '!**/skip/keep']) == {'skip/keep/e.txt'}

def test_file_masks_filter_before_grep(tmp_path: Path) -> None:
    _write(tmp_path, 'Cargo.lock')
    _write(tmp_path, 'Cargo.toml')
    _write(tmp_path, 'sub/Cargo.lock')
    assert _found([tmp_path], file_include_mask=['Cargo.lock']) == {'Cargo.lock', 'sub/Cargo.lock'}
    assert _found([tmp_path], file_include_mask=['Cargo.*'],
                  file_exclude_mask=['*.toml']) == {'Cargo.lock', 'sub/Cargo.lock'}

def test_many_files_are_searched_in_chunks(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(search_mod, '_MAX_ARGS_CHARS', 200)
    names = {f'f{i:02d}.txt' for i in range(40)}
    for name in names:
        _write(tmp_path, name)
    assert _found([tmp_path]) == names

def test_symlinked_directory_is_not_followed(tmp_path: Path) -> None:
    _write(tmp_path, 'real/a.txt')
    (tmp_path / 'link').symlink_to(tmp_path / 'real', target_is_directory=True)
    assert _found([tmp_path]) == {'real/a.txt'}

def test_invalid_pattern_fails_even_without_files(tmp_path: Path) -> None:
    batch = search([SearchItem(directory=[str(tmp_path)], pattern='(')])
    assert batch.errors and (not batch.results)

def test_missing_directory_fails(tmp_path: Path) -> None:
    batch = search([SearchItem(directory=[str(tmp_path / 'missing')], pattern='x')])
    assert batch.errors