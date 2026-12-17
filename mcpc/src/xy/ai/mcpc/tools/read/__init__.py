"""Read tool – returns file contents, optionally sliced by line, character offset, or marker, for a batch of items."""
import hashlib
import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools.function_registry import FunctionRegistry
from xy.ai.mcpc.tools._tool_helpers import require_items, batch_tool_result, batch_schema
from xy.ai.mcpc.tools.results import BatchResult, ItemError, ItemResult
from xy.ai.mcpc.server.session import Session
from xy.ai.mcpc.tools.tool_registry import ToolFeature
__all__ = [
    'ReadError',
    'ReadItem',
    'ReadResult',
    'ReadItemError',
    'ReadBatchResult',
    'read_file',
    'ReadTool',
    'register_read_tool']
_CACHE_STATE_KEY = '_read_cache'

class ReadError(Exception):
    """Raised when a file cannot be read or the requested range is invalid."""

@dataclass(frozen=True)
class ReadItem:
    """One file (optionally sliced to a range) to read.

    A negative limit selects a suffix. An explicit start can narrow that suffix.

    Attributes:
        path: Absolute path to file (must exist and be readable).
        min_line: Range start as line number, inclusive, 1-based. Mutually exclusive with
                  min_char and start.
        max_line: Range end as line number, inclusive, 1-based, or a negative count of
                  lines to read from the end of the file. Mutually exclusive with
                  max_char and end.
        min_char: Range start as character offset, inclusive, 0-based. Mutually exclusive with
                  min_line and start.
        max_char: Range end as character offset, exclusive, 0-based, or a negative count
                  of characters to read from the end of the file. Mutually exclusive with
                  max_line and end.
        start: Range start as unique substring marker (inclusive). Mutually exclusive with
               min_line and min_char. Marker must occur exactly once in file.
        end: Range end as unique substring marker (inclusive). Mutually exclusive with
             max_line and max_char. Marker must occur exactly once in file.
    """
    path: str
    min_line: int | None = None
    max_line: int | None = None
    min_char: int | None = None
    max_char: int | None = None
    start: str | None = None
    end: str | None = None

@dataclass(frozen=True)
class ReadResult(ItemResult):
    """Result of reading a single file, mirroring its input path for result association."""
    path: str
    content: str
    checksum: str
    is_full_file: bool
    unchanged: str | None = None
    'Explanatory message if identical to a previous read with the same parameters, else None (set by :class:`ReadTool`, never by :func:`read_file`).'

    def key(self) -> dict[str, Any]:
        return {'path': self.path}

    def payload(self) -> dict[str, Any]:
        if self.unchanged:
            return {'checksum': self.checksum, 'unchanged': self.unchanged}
        return {'checksum': self.checksum, 'content': self.content}

@dataclass(frozen=True)
class ReadItemError(ItemError):
    """Error reading a single file, mirroring its input path for result association."""
    path: str

    def key(self) -> dict[str, Any]:
        return {'path': self.path}

class ReadBatchResult(BatchResult[ReadResult, ReadItemError]):
    """Result of :func:`read_file`.

    Attributes:
        results: One :class:`ReadResult` per successfully read file.
        errors: One :class:`ReadItemError` per file that failed.
    """

def _cache_key(session_id: str, item: ReadItem) -> str:
    payload = json.dumps({'session': session_id, 'item': item.__dict__}, sort_keys=True)
    return hashlib.sha256(payload.encode('utf-8')).hexdigest()

def _read_one(item: ReadItem) -> ReadResult:
    if item.min_line is not None and item.min_char is not None:
        raise ReadError('``min_line`` and ``min_char`` are mutually exclusive.')
    if item.max_line is not None and item.max_char is not None:
        raise ReadError('``max_line`` and ``max_char`` are mutually exclusive.')
    if item.min_line is not None and item.start is not None:
        raise ReadError('``min_line`` and ``start`` are mutually exclusive.')
    if item.min_char is not None and item.start is not None:
        raise ReadError('``min_char`` and ``start`` are mutually exclusive.')
    if item.max_line is not None and item.end is not None:
        raise ReadError('``max_line`` and ``end`` are mutually exclusive.')
    if item.max_char is not None and item.end is not None:
        raise ReadError('``max_char`` and ``end`` are mutually exclusive.')
    file_path = Path(item.path)
    if not file_path.is_absolute():
        raise ReadError('Path must be absolute.')
    if not file_path.exists():
        raise ReadError(f'File not found: {file_path}')
    if not file_path.is_file():
        raise ReadError("Not a regular file. Don't read directories with this tool!")
    raw_bytes = file_path.read_bytes()
    text = raw_bytes.decode('utf-8', errors='replace')
    lines = text.splitlines(keepends=True)
    total_lines = len(lines)

    def line_start_offset(line_num: int) -> int:
        n = max(0, min(line_num - 1, total_lines))
        return sum((len(l) for l in lines[:n]))

    def line_end_offset(line_num: int) -> int:
        n = max(0, min(line_num, total_lines))
        return sum((len(l) for l in lines[:n]))
    if item.start is not None:
        start_count = text.count(item.start)
        if start_count == 0:
            raise ReadError('Start marker not found in file.')
        if start_count > 1:
            raise ReadError(f'Start marker is ambiguous – found {start_count} occurrences in file.')
        region_start = text.index(item.start)
    elif item.min_line is not None:
        region_start = line_start_offset(item.min_line)
    elif item.min_char is not None:
        region_start = item.min_char
    else:
        region_start = 0
    tail_start = None
    region_end = len(text)
    if item.end is not None:
        end_count = text.count(item.end)
        if end_count == 0:
            raise ReadError('End marker not found in file.')
        if end_count > 1:
            raise ReadError(f'End marker is ambiguous – found {end_count} occurrences in file.')
        region_end = text.index(item.end) + len(item.end)
    elif item.max_line is not None:
        if item.max_line < 0:
            tail_start = line_start_offset(total_lines + item.max_line + 1)
        else:
            region_end = line_end_offset(item.max_line)
    elif item.max_char is not None:
        if item.max_char < 0:
            tail_start = max(0, len(text) + item.max_char)
        else:
            region_end = item.max_char
    if tail_start is not None:
        region_start = max(region_start, tail_start)
    if region_end < region_start:
        raise ReadError('Resolved end position must not lie before the resolved start position.')
    is_full_file = item.min_line is None and item.max_line is None and (
        item.min_char is None) and (
            item.max_char is None) and (
                item.start is None) and (
                    item.end is None)
    if tail_start is not None:
        is_full_file = region_start == 0
    elif not is_full_file and len(text) and (region_end - region_start > 0.7 * len(text)):
        region_start = 0
        region_end = len(text)
        is_full_file = True
    sliced = text[region_start:region_end]
    checksum = hashlib.sha256(sliced.encode('utf-8')).hexdigest()
    return ReadResult(path=item.path, content=sliced, checksum=checksum, is_full_file=is_full_file)

def read_file(items: list[ReadItem]) -> ReadBatchResult:
    """Read one or more files, each optionally sliced to a range.

    Args:
        items: Files to read. Must be non-empty.

    Returns:
        ReadBatchResult: one result per successfully read file, one error per failed file.

    Raises:
        ReadError: If items is empty.

    Note:
        Line numbering is 1-based (first line is 1). Character offsets are 0-based.
    """
    if not items:
        raise ReadError("'items' must be a non-empty list.")
    results: list[ReadResult] = []
    errors: list[ReadItemError] = []
    for item in items:
        try:
            results.append(_read_one(item))
        except ReadError as exc:
            errors.append(ReadItemError(path=item.path, error=str(exc)))
    return ReadBatchResult(results=results, errors=errors)

def _read_file_cached(items: list[ReadItem], session: Session) -> ReadBatchResult:
    """Wrap :func:`read_file`'s per-item logic with session-scoped change detection.

    Kept in the MCP layer (needs ``session``); :func:`read_file` itself stays
    session-agnostic and never sets :attr:`ReadResult.unchanged`.
    """
    results: list[ReadResult] = []
    errors: list[ReadItemError] = []
    with session.lock:
        cache: dict[str, str] = session.state.setdefault(_CACHE_STATE_KEY, {})
        for item in items:
            try:
                result = _read_one(item)
            except ReadError as exc:
                errors.append(ReadItemError(path=item.path, error=str(exc)))
                continue
            key = _cache_key(session.id, item)
            unchanged = cache.get(key) == result.checksum
            cache[key] = result.checksum
            if unchanged:
                result = ReadResult(
                    path=result.path,
                    content=result.content,
                    checksum=result.checksum,
                    is_full_file=result.is_full_file,
                    unchanged='Content unchanged since the last identical read. Use the former read result.')
            results.append(result)
    return ReadBatchResult(results=results, errors=errors)

class ReadTool(ToolDefinition):
    name = 'read_file'
    features = frozenset({ToolFeature.INPUT_LINENO})
    title = 'Read file content'
    description = 'Read one or more files as text, optionally sliced to a range, for a batch of items.'
    _ITEM_PROPERTIES = {
        'path': {
            'type': 'string',
            'description': 'Absolute file path.'},
        'min_line': {
            'type': 'integer',
            'description': 'Range start: line number, inclusive, 1-based. Excludes start and min_char.',
            'minimum': 1},
        'max_line': {
            'type': 'integer',
                    'description': 'Inclusive 1-based end line, or a negative count of lines from the file end (e.g. -10 reads the last 10 lines). Excludes end and max_char.'},
        'min_char': {
            'type': 'integer',
            'description': 'Range start: character offset, inclusive, 0-based. Excludes min_line.',
            'minimum': 0},
        'max_char': {
            'type': 'integer',
            'description': 'Exclusive 0-based end offset, or a negative count of characters from the file end. Excludes end and max_line.'},
        'start': {
            'type': 'string',
            'description': 'Range start: unique marker substring, inclusive. Excludes min_line and min_char.'},
        'end': {
            'type': 'string',
            'description': 'Range end: unique marker substring, inclusive. Excludes max_line and max_char.'}}
    _ITEM_REQUIRED = ['path']
    _ITEMS_DESCRIPTION = 'Files to read.'
    input_schema = batch_schema(_ITEM_PROPERTIES, _ITEM_REQUIRED, _ITEMS_DESCRIPTION)

    def handle(self, ctx: ToolContext) -> ToolResult:
        """Delegate to :func:`_read_file_cached`, translating the MCP schema to/from the Python API."""
        raw_items, error = require_items(ctx)
        if error is not None:
            return error
        items = [
            ReadItem(
                path=it['path'],
                min_line=it.get('min_line'),
                max_line=it.get('max_line'),
                min_char=it.get('min_char'),
                max_char=it.get('max_char'),
                start=it.get('start'),
                end=it.get('end')) for it in raw_items]
        batch = _read_file_cached(items, ctx.session)
        return batch_tool_result(batch, auto_approve=all((r.is_full_file for r in batch.results)))

def register_read_tool(registry: ToolRegistry, functions: FunctionRegistry) -> None:
    registry.register(ReadTool())
    functions.register(read_file)