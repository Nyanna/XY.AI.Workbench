"""Search tool – recursive extended-regex search for retrieval, for a batch of items."""
import fnmatch
import os
from dataclasses import dataclass, replace
from pathlib import Path
from typing import Any
from xy.ai.mcpc.tools._directories import normalize_directories
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolFeature, ToolRegistry, ToolResult
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.process import LaunchError, ProcessResult, run_process
from xy.ai.mcpc.tools.function_registry import FunctionRegistry
from xy.ai.mcpc.tools._tool_helpers import MATCH_LINE_LENGTH, batch_schema, format_match_line, handle_batch_tool
from xy.ai.mcpc.tools._mcpcignore import is_allowed, is_excluded
from xy.ai.mcpc.tools.results import BatchResult, ItemError, ItemResult
import re
from xy.ai.mcpc.tools.ast import core
from pathspec import PathSpec
__all__ = [
    'SearchError',
    'SearchLineMatch',
    'SearchNodeMatch',
    'SearchMatch',
    'SearchItem',
    'SearchResult',
    'SearchItemError',
    'SearchBatchResult',
    'SEARCH_DESCRIPTION',
    'search',
    'SearchTool',
    'register_search_tool']
_DEFAULT_LIMIT = 15
_INTENTS_WITHOUT_LOCATION = ('probe', 'survey', 'sample', 'check_existence', 'find_examples_or_conventions')
_INTENTS_WITH_LOCATION = ('locate_for_edit', 'retrieve_context', 'locate_error', 'edit')
_INTENTS = _INTENTS_WITHOUT_LOCATION + _INTENTS_WITH_LOCATION
_DEFAULT_INTENT = 'survey'
_MAX_LIMIT = 50
_MAX_ARGS_CHARS = 100000
_FILE_ERROR_SUFFIXES = (': Permission denied', ': No such file or directory')

class SearchError(Exception):
    """Raised when a search cannot be executed or its output cannot be parsed."""

@dataclass(frozen=True)
class SearchLineMatch:
    """A single matching line within a file."""
    lineno: int
    match: str
    truncated: bool = False

@dataclass(frozen=True)
class SearchNodeMatch:
    """Matching lines attributed to the most specific enclosing AST node."""
    node_id: str
    matches: list[SearchLineMatch]

@dataclass(frozen=True)
class SearchMatch:
    """All matches found within a single file.

    ``nodes`` is set instead of relying on ``matches`` only if the file could be
    resolved to AST nodes; lines outside any node are kept under ``matches``.
    ``hidden`` is the number of further matches in this file removed to satisfy the limit.
    """
    directory: str
    filename: str
    matches: list[SearchLineMatch]
    nodes: list[SearchNodeMatch] | None = None
    hidden: int = 0

@dataclass(frozen=True)
class SearchItem:
    """One independent search to run.

    Attributes:
        directory: Absolute paths of the directories to search recursively; an existing file is
            searched on its own.
        pattern: Extended regular expression (grep -E syntax) to search for.
        file_exclude_mask: Globs on the file base name, passed to grep --exclude; files whose base name matches one are skipped.
        file_include_mask: Globs on the file base name, passed to grep --include; if given, only files whose base name matches one are searched.
        dir_exclude_mask: Gitignore-style glob masks; files whose absolute directory path matches one are skipped.
        dir_include_mask: Gitignore-style glob masks; if given, only files whose absolute directory path matches one are searched.
        limit: Maximum number of matches to return (1..``_MAX_LIMIT``). Applies per item, not per batch.
        intent: Purpose of this search (one of ``_INTENTS``); intents with location information also
            return line numbers / AST node ids. Defaults to ``_DEFAULT_INTENT``.
    """
    directory: list[str]
    pattern: str
    file_exclude_mask: list[str] | None = None
    file_include_mask: list[str] | None = None
    dir_exclude_mask: list[str] | None = None
    dir_include_mask: list[str] | None = None
    limit: int = _DEFAULT_LIMIT
    intent: str | None = None

@dataclass(frozen=True)
class SearchResult(ItemResult):
    """Result of a single search.

    Attributes:
        directory: The directory list exactly as given in the input.
        matches: The matches found, grouped by file (empty if none).
        warnings: Set if ``limit`` was reached and further matches may exist, and, separately,
            if match lines exceeded the maximum length and were shortened with an ellipsis.
    """
    directory: list[str]
    matches: list[SearchMatch]

    def key(self) -> dict[str, Any]:
        return {'directory': self.directory}

@dataclass(frozen=True)
class SearchItemError(ItemError):
    """Error running a single search, mirroring its input for result association."""
    directory: list[str]
    pattern: str

    def key(self) -> dict[str, Any]:
        return {'directory': self.directory, 'pattern': self.pattern}

class SearchBatchResult(BatchResult[SearchResult, SearchItemError]):
    """Result of :func:`search`.

    Attributes:
        results: One :class:`SearchResult` per successfully executed search.
        errors: One :class:`SearchItemError` per search that failed.
    """

def _make_line_match(lineno: int, text: str) -> SearchLineMatch:
    match, truncated = format_match_line(text)
    return SearchLineMatch(lineno=lineno, match=match, truncated=truncated)

def _parse_search_stdout(stdout: str) -> list[SearchMatch]:
    """Parse 'path:line:content' stdout into :class:`SearchMatch` objects, grouped by file."""
    grouped: dict[tuple[str, str], list[SearchLineMatch]] = {}
    order: list[tuple[str, str]] = []
    for line in stdout.splitlines():
        if not line:
            continue
        path, sep, rest = line.partition(':')
        if not sep:
            raise SearchError(f'Cannot parse search output line: {line!r}')
        lineno_str, sep, match = rest.partition(':')
        if not sep or not lineno_str.isdigit():
            raise SearchError(f'Cannot parse search output line: {line!r}')
        directory, _, filename = path.rpartition('/')
        key = (directory, filename)
        if key not in grouped:
            grouped[key] = []
            order.append(key)
        grouped[key].append(_make_line_match(int(lineno_str), match))
    return [SearchMatch(directory=d, filename=f, matches=grouped[d, f]) for d, f in order]

def _apply_limit(matches: list[SearchMatch], limit: int) -> tuple[list[SearchMatch], int]:
    """Reduce ``matches`` to at most ``limit`` lines.

    Step by step, one match per file (from the last file backwards) is dropped from every file that
    keeps more than one match; the number dropped is recorded in ``SearchMatch.hidden``. If every file
    is down to one match and the limit is still exceeded, trailing files are dropped.

    Returns:
        Tuple ``(matches, hidden_files)``.
    """
    kept = [len(m.matches) for m in matches]
    total = sum(kept)
    while total > limit:
        reducible = [i for i in reversed(range(len(kept))) if kept[i] > 1]
        if not reducible:
            break
        for i in reducible:
            kept[i] -= 1
            total -= 1
            if total <= limit:
                break
    hidden_files = max(0, len(kept) - limit) if total > limit else 0
    limited = [replace(m, matches=m.matches[:k], hidden=len(m.matches) - k)
               for m, k in zip(matches[:len(kept) - hidden_files], kept)]
    return (limited, hidden_files)

def _as_list(value: list[str] | str | None) -> list[str]:
    """Normalize an optional list into a list (empty if ``None``).

    A bare string is tolerated and treated as a single list item, even though
    this violates the schema.
    """
    if value is None:
        return []
    if isinstance(value, str):
        return [value]
    return list(value)

def _drop_file_errors(result: ProcessResult) -> ProcessResult:
    """Remove grep's per-file errors (unreadable or meanwhile vanished files); they are noise for the caller.

    If nothing but such lines was reported on stderr, grep's exit code 2 is mapped to
    0 (matches found) or 1 (no matches), so these entries do not fail the search.
    """
    if not result.stderr:
        return result
    lines = result.stderr.splitlines()
    kept = [line for line in lines if not line.endswith(_FILE_ERROR_SUFFIXES)]
    if len(kept) == len(lines):
        return result
    stderr = '\n'.join(kept)
    exit_code = result.exit_code
    if not kept and exit_code == 2:
        exit_code = 0 if result.stdout.strip() else 1
    return ProcessResult(exit_code=exit_code, stdout=result.stdout, stderr=stderr)

class _DirMasks:
    """Gitignore-style glob masks (gitwildmatch) on the absolute directory path of a file.

    A file is selected if no exclude mask matches and, if include masks are given, one of them matches.
    """

    def __init__(self, dir_exclude: list[str] | None, dir_include: list[str] | None) -> None:
        self._dir_exclude = self._spec(dir_exclude)
        self._dir_include = self._spec(dir_include)
        '# A negated exclude may re-select something below an excluded directory.'
        self._prunable = self._dir_exclude is not None and all(
            (p.include is not False for p in self._dir_exclude.patterns))

    @staticmethod
    def _spec(masks: list[str] | str | None) -> PathSpec | None:
        lines = _as_list(masks)
        return PathSpec.from_lines('gitwildmatch', lines) if lines else None

    @staticmethod
    def _key(directory: Path) -> str:
        return directory.as_posix().lstrip('/')

    def selects(self, path: Path) -> bool:
        key = self._key(path.parent)
        if self._dir_exclude and self._dir_exclude.match_file(key):
            return False
        return not self._dir_include or self._dir_include.match_file(key)

    def prunes(self, directory: Path) -> bool:
        """Whether no file at or below ``directory`` can be selected."""
        return self._prunable and bool(self._dir_exclude.match_file(self._key(directory)))

def _file_selected(name: str, include: list[str], exclude: list[str]) -> bool:
    """grep's ``--include``/``--exclude`` semantics on the base name, every exclude given after every include."""
    if any((fnmatch.fnmatchcase(name, glob) for glob in exclude)):
        return False
    return not include or any((fnmatch.fnmatchcase(name, glob) for glob in include))

def _candidate_files(paths: list[Path], dir_masks: _DirMasks, file_include: list[str], file_exclude: list[str], extra_rules: list[str] | tuple[str, ...] | None=None) -> list[Path]:
    """Visible regular files at or below ``paths`` (a file path stands for itself), in a stable order.

    Explicitly excluded directories and directories pruned by ``dir_masks`` are not entered, so large
    ignored trees (build output, models, vendored sources) cost nothing. Symlinks are not followed.
    """
    found: dict[Path, None] = {}

    def consider(file: Path) -> None:
        if _file_selected(file.name, file_include, file_exclude) and dir_masks.selects(file) and is_allowed(file, extra_rules):
            found.setdefault(file, None)
    for path in paths:
        if path.is_file():
            consider(path)
            continue
        if is_excluded(path, extra_rules) or dir_masks.prunes(path):
            continue
        stack = [path]
        while stack:
            directory = stack.pop()
            try:
                with os.scandir(directory) as scan:
                    entries = sorted(scan, key=lambda e: e.name)
            except OSError:
                continue
            subdirs: list[Path] = []
            for entry in entries:
                try:
                    if entry.is_dir(follow_symlinks=False):
                        sub = Path(entry.path)
                        if not is_excluded(sub, extra_rules) and (not dir_masks.prunes(sub)):
                            subdirs.append(sub)
                    elif entry.is_file(follow_symlinks=False):
                        consider(Path(entry.path))
                except OSError:
                    continue
            stack.extend(reversed(subdirs))
    return list(found)

def _arg_chunks(files: list[Path]) -> list[list[str]]:
    """Split ``files`` into command-line chunks below :data:`_MAX_ARGS_CHARS`."""
    chunks: list[list[str]] = []
    chunk: list[str] = []
    size = 0
    for file in files:
        arg = str(file)
        if chunk and size + len(arg) + 1 > _MAX_ARGS_CHARS:
            chunks.append(chunk)
            chunk, size = ([], 0)
        chunk.append(arg)
        size += len(arg) + 1
    if chunk:
        chunks.append(chunk)
    return chunks

def _run_search(directory: list[str], pattern: str, *, file_exclude_mask: list[str] | None=None, file_include_mask: list[str] | None=None, dir_exclude_mask: list[str] | None=None, dir_include_mask: list[str] | None=None, extra_rules: list[str] | tuple[str, ...] | None=None) -> ProcessResult:
    """Recursively search one or more directories for ``pattern`` (extended regexp).

    Files are collected first (see :func:`_candidate_files`) and then handed to grep, so ignored
    trees are neither traversed nor read.

    Args:
        directory: Absolute paths of the directories to search; an existing file is searched on
            its own, with its path reported relative to its parent directory.
        pattern: Extended regular expression (grep -E syntax).
        file_exclude_mask: Globs on the file base name (grep --exclude semantics); files whose base name matches one are skipped.
        file_include_mask: Globs on the file base name (grep --include semantics); if given, only files whose base name matches one are searched.
        dir_exclude_mask: Gitignore-style glob masks; files whose absolute directory path matches one are skipped.
        dir_include_mask: Gitignore-style glob masks; if given, only files whose absolute directory path matches one are searched.
        extra_rules: Additional ``.mcpcignore`` allow lines for this call.

    Returns:
        A ProcessResult with:
            exit_code: 0 if matches were found, 1 if none were found, >=2 on search error.
            stdout: Matching lines as 'path:line:content', with ``path`` relative to
                whichever searched directory it was found under.
            stderr: Standard error output.

    Raises:
        SearchError: If a directory is not absolute.
        SearchError: If a directory does not exist (neither directory nor file).
        SearchError: If no directory is given.
        SearchError: If pattern is empty.
        SearchError: If search binary cannot be launched.
    """
    paths = list(dict.fromkeys((Path(d) for d in _as_list(directory))))
    if not paths:
        raise SearchError('At least one directory is required.')
    for path in paths:
        if not path.is_absolute():
            raise SearchError('directory must be an absolute path.')
        if not (path.is_dir() or path.is_file()):
            raise SearchError('Directory not found or not a directory.')
    if not pattern:
        raise SearchError('pattern must not be empty.')
    files = _candidate_files(
        paths,
        _DirMasks(
            dir_exclude_mask,
            dir_include_mask),
        _as_list(file_include_mask),
        _as_list(file_exclude_mask),
        extra_rules)
    cmd = [
        'grep',
        '--with-filename',
        '--line-number',
        '--extended-regexp',
        '--binary-files=without-match',
        '--devices=skip',
        '--color=never',
        '--',
        pattern]
    results: list[ProcessResult] = []
    '# Without files grep still runs on the (skipped) null device to report an invalid pattern.'
    for chunk in _arg_chunks(files) or [[os.devnull]]:
        try:
            results.append(_drop_file_errors(run_process([*cmd, *chunk])))
        except LaunchError as exc:
            raise SearchError(f'Failed to launch: {exc}') from exc
    worst = max((r.exit_code for r in results))
    exit_code = worst if worst >= 2 else min((r.exit_code for r in results))
    stdout = '\n'.join((r.stdout.rstrip('\n') for r in results if r.stdout))
    stderr = '\n'.join((r.stderr.rstrip('\n') for r in results if r.stderr))
    prefixes = sorted((str(p).rstrip('/') + '/' for p in normalize_directories(paths)), key=len, reverse=True)
    prefix_pattern = '|'.join((re.escape(p) for p in prefixes))
    stdout = re.sub(f'^(?:{prefix_pattern})', '', stdout, flags=re.MULTILINE)
    return ProcessResult(exit_code=exit_code, stdout=stdout, stderr=stderr)

def _search_one(item: SearchItem, extra_rules: list[str] | tuple[str, ...] | None=None) -> SearchResult:
    if not 1 <= item.limit <= _MAX_LIMIT:
        raise SearchError(f'limit must be between 1 and {_MAX_LIMIT}.')
    result = _run_search(
        item.directory,
        item.pattern,
        file_exclude_mask=item.file_exclude_mask,
        file_include_mask=item.file_include_mask,
        dir_exclude_mask=item.dir_exclude_mask,
        dir_include_mask=item.dir_include_mask,
        extra_rules=extra_rules)
    if result.exit_code >= 2:
        raise SearchError(f'search failed (exit code {result.exit_code}): {result.stderr}')
    matches = _parse_search_stdout(result.stdout)
    total_lines = sum((len(m.matches) for m in matches))
    matches, hidden_files = _apply_limit(matches, item.limit)
    warnings: list[str] = []
    if total_lines > item.limit:
        hint = 'narrow pattern, directory or the file/dir masks'
        if item.limit < _MAX_LIMIT:
            hint += f', or raise limit (max {_MAX_LIMIT})'
        warnings.append(f'Limit of {item.limit} matches reached (total {total_lines}); {hint}.')
    if hidden_files:
        warnings.append(f'{hidden_files} files are hidden.')
    shortened = sum((lm.truncated for m in matches for lm in m.matches))
    if shortened:
        warnings.append(
            f'{shortened} match line(s) exceeded {MATCH_LINE_LENGTH} characters and were shortened in the middle.')
    return SearchResult(directory=item.directory, matches=matches, warnings=tuple(warnings))

def _resolve_nodes(match: SearchMatch, roots: list[str]) -> SearchMatch:
    """Regroup a file's line matches by the most specific enclosing AST node.

    ``match`` paths are relative to one of ``roots``. Files that cannot be parsed
    are returned unchanged. Lines not covered by any node stay in ``matches``.
    """
    relative = f'{match.directory}/{match.filename}' if match.directory else match.filename
    candidates = (r / relative for r in normalize_directories([Path(r) for r in roots]))
    path = next((str(c) for c in candidates if c.is_file()), None)
    if path is None:
        return match
    try:
        located = core.locate_all(core.load(path)[1])
    except (core.AstError, OSError):
        return match
    by_node: dict[str, list[SearchLineMatch]] = {}
    unresolved: list[SearchLineMatch] = []
    for lm in match.matches:
        loc = core.most_specific(located, lm.lineno, lm.lineno)
        if loc is None:
            unresolved.append(lm)
        else:
            by_node.setdefault(loc.node_id, []).append(lm)
    nodes = [SearchNodeMatch(node_id=nid, matches=lms) for nid, lms in by_node.items()]
    return SearchMatch(
        directory=match.directory,
        filename=match.filename,
        matches=unresolved,
        nodes=nodes,
        hidden=match.hidden)

def search(items: list[SearchItem], *, with_nodes: bool=False, extra_rules: list[str] | tuple[str, ...] | None=None) -> SearchBatchResult:
    """Run one or more independent searches. Limits apply per item, not per batch.

    Args:
        items: Searches to run. Must be non-empty.
        with_nodes: If true, items with a location intent resolve matched lines to AST node ids
            (see :class:`SearchMatch`).
        extra_rules: Additional ``.mcpcignore`` allow lines for this call.

    Returns:
        SearchBatchResult: one result per successful search, one error per failed search.

    Raises:
        SearchError: If items is empty.
    """
    if not items:
        raise SearchError("'items' must be a non-empty list.")
    results: list[SearchResult] = []
    errors: list[SearchItemError] = []
    for item in items:
        try:
            effective = item.intent if item.intent is not None else _DEFAULT_INTENT
            _check_intent(effective)
            result = _search_one(item, extra_rules)
            if effective in _INTENTS_WITH_LOCATION and with_nodes:
                result = replace(result, matches=[_resolve_nodes(m, item.directory) for m in result.matches])
            results.append(result)
        except SearchError as exc:
            errors.append(SearchItemError(directory=item.directory, pattern=item.pattern, error=str(exc)))
    return SearchBatchResult(results=results, errors=errors)

def _check_intent(intent: str) -> None:
    if intent not in _INTENTS:
        raise SearchError(f'Invalid intent {intent!r}; expected one of {', '.join(_INTENTS)}.')
SEARCH_DESCRIPTION = 'Run one or more independent searches with an extended regular expression, for a batch of items. Always use the file/dir include and exclude masks. Within a known file use `ast_find`.'

class SearchTool(ToolDefinition):
    name = 'search'
    title = 'Search code, text, id, and content within directories'
    description = SEARCH_DESCRIPTION
    _ITEM_PROPERTIES = {
        'directory': {
            'type': 'array',
            'items': {
                'type': 'string'},
            'minItems': 1,
            'description': 'Absolute paths of the directories to search recursively. Always use the narrowest subtree(s) that are likely to contain the target files.'},
        'pattern': {
            'type': 'string',
                    'description': 'Extended regular expression to search for. Make the pattern as specific as possible to reduce noise.'},
        'file_exclude_mask': {
            'type': 'array',
            'items': {
                'type': 'string'},
            'description': "Globs passed to grep --exclude; matching files are skipped, e.g. '*.min.js'. Always set this to exclude minified and generated files."},
        'file_include_mask': {
            'type': 'array',
            'items': {
                'type': 'string'},
            'description': "Globs passed to grep --include; if given, only matching files are searched, e.g. '*.py'. Always set this to restrict the search to the relevant file types; omit only when the file type is unknown."},
        'dir_exclude_mask': {
            'type': 'array',
            'items': {
                'type': 'string'},
            'description': "Gitignore-style globs on the absolute path of the directory containing the file; files in matching directories are skipped, e.g. 'node_modules', '**/build/output'. Always set this to exclude build artefacts and dependencies."},
        'dir_include_mask': {
            'type': 'array',
            'items': {
                'type': 'string'},
            'description': "Gitignore-style globs on the absolute path of the directory containing the file; if given, only files in matching directories are searched, e.g. 'src'."},
        'limit': {
            'type': 'integer',
            'description': 'Maximum number of matching lines to return for this item.',
            'default': _DEFAULT_LIMIT,
            'minimum': 1,
            'maximum': _MAX_LIMIT},
        'intent': {
            'type': 'string',
            'description': 'Different intents deliver location information like node ID or line numbers',
            'enum': list(_INTENTS),
            'default': _DEFAULT_INTENT}}
    _ITEM_REQUIRED = ['directory', 'pattern']
    _ITEMS_DESCRIPTION = 'Independent searches to run.'
    input_schema = batch_schema(_ITEM_PROPERTIES, _ITEM_REQUIRED, _ITEMS_DESCRIPTION)

    def __init__(self, registry: ToolRegistry) -> None:
        self._registry = registry

    def handle(self, ctx: ToolContext) -> ToolResult:
        """Delegate to :func: translating the MCP schema to/from the Python API."""
        with_lines = self._registry.session_has_feature(ctx.session, ToolFeature.INPUT_LINENO)
        with_nodes = self._registry.session_has_feature(ctx.session, ToolFeature.INPUT_ASTID)
        intents: dict[int, str] = {}

        def item_factory(it: dict[str, Any]) -> SearchItem:
            return SearchItem(
                directory=it['directory'],
                pattern=it['pattern'],
                file_exclude_mask=it.get('file_exclude_mask'),
                file_include_mask=it.get('file_include_mask'),
                dir_exclude_mask=it.get('dir_exclude_mask'),
                dir_include_mask=it.get('dir_include_mask'),
                limit=int(
                    it.get(
                        'limit',
                        _DEFAULT_LIMIT)),
                intent=it.get('intent'))

        def line_dicts(lms: list[SearchLineMatch], with_lineno: bool) -> list[Any]:
            if with_lineno:
                return [{'lineno': lm.lineno, 'match': lm.match} for lm in lms]
            return [lm.match for lm in lms]

        def file_dict(m: SearchMatch, item_intent: str) -> dict[str, Any]:
            located = item_intent in _INTENTS_WITH_LOCATION
            entry: dict[str, Any] = {'path': f'{m.directory}/{m.filename}' if m.directory else m.filename}
            if m.hidden:
                entry['notice'] = f'{m.hidden} additional matches hidden'
            if m.nodes:
                entry['nodes'] = [{'id': n.node_id, 'matches': line_dicts(
                    n.matches, located and with_lines)} for n in m.nodes]
            if m.matches:
                lines = line_dicts(m.matches, located and (with_lines or with_nodes))
                entry['matches'] = lines if located else list(dict.fromkeys(lines))
            return entry

        def result_payload(r: SearchResult) -> dict[str, Any]:
            if not r.matches:
                return {}
            return {'matches': [file_dict(m, intents[id(r)]) for m in r.matches]}

        def run(items: list[SearchItem]) -> SearchBatchResult:
            results: list[SearchResult] = []
            errors: list[SearchItemError] = []
            for item in items:
                batch = search([item], with_nodes=with_nodes, extra_rules=ctx.session.extra_allow)
                effective = item.intent if item.intent is not None else _DEFAULT_INTENT
                for r in batch.results:
                    intents[id(r)] = effective
                results += batch.results
                errors += batch.errors
            return SearchBatchResult(results=results, errors=errors)
        return handle_batch_tool(ctx, item_factory, run, SearchError, result_payload)

def register_search_tool(registry: ToolRegistry, functions: FunctionRegistry) -> None:
    registry.register(SearchTool(registry))
    functions.register(search)