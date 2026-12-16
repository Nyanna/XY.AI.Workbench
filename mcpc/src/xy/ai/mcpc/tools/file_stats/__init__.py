"""File stats tool – returns file metrics for access and processing planning, for a batch of items.

Provides compact metrics including complexity, timestamps, size, line/word
counts, line length statistics, and average words per line.
"""
import hashlib
import re
from dataclasses import asdict, dataclass
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Literal
from xy.ai.mcpc.tools.tool_registry import ToolDefinition, ToolRegistry, ToolResult
from xy.ai.mcpc.tools.tool_context import ToolContext
from xy.ai.mcpc.tools._tool_helpers import handle_batch_tool, batch_schema
from xy.ai.mcpc.tools.function_registry import FunctionRegistry
from xy.ai.mcpc.tools.results import BatchResult, ItemError, ItemResult
__all__ = [
    'FileStatsError',
    'FileStatsItem',
    'FileStatsMode',
    'FileStatsResult',
    'MinimalFileStatsResult',
    'FileStatsItemError',
    'FileStatsBatchResult',
    'TextStatsResult',
    'compute_text_stats',
    'compute_file_stats',
    'file_stats',
    'FileStatsTool',
    'register_file_stats_tool']

class FileStatsError(Exception):
    """Raised when file metrics cannot be computed."""
FileStatsMode = Literal['full', 'minimal']

@dataclass(frozen=True)
class FileStatsItem:
    """One file to compute metrics for.

    Attributes:
        path: Absolute path to file (must exist and be a regular file).
        mode: Return full metrics (default) or only basic metrics.
    """
    path: str
    mode: FileStatsMode = 'full'

@dataclass(frozen=True)
class FileStatsResult(ItemResult):
    path: str
    size_bytes: int
    lines: int
    words: int
    complexity: float
    created: str
    modified: str
    accessed: str
    line_length_max: int
    line_length_min: int
    line_length_avg: float
    words_per_line_avg: float
    checksum: str

    def key(self) -> dict[str, Any]:
        return {'path': self.path}

@dataclass(frozen=True)
class MinimalFileStatsResult(ItemResult):
    """File metrics for reports that already provide the path separately."""
    path: str
    size_bytes: int
    lines: int
    words: int
    modified: str
    words_per_line_avg: float

    def key(self) -> dict[str, Any]:
        return {'path': self.path}

    def payload(self) -> dict[str, Any]:
        payload = super().payload()
        payload.pop('path')
        return payload

@dataclass(frozen=True)
class FileStatsItemError(ItemError):
    """Error computing metrics for a single file, mirroring its input path for result association."""
    path: str

    def key(self) -> dict[str, Any]:
        return {'path': self.path}

class FileStatsBatchResult(BatchResult[FileStatsResult | MinimalFileStatsResult, FileStatsItemError]):
    """Results in the requested mode for successful files, and per-file errors."""

def _calculate_complexity(text: str) -> float:
    """Calculate data structure complexity (0.0 to 1.0).

    Based on character set diversity and pattern variation.
    """
    if not text:
        return 0.0
    has_alpha = bool(re.search('[a-zA-Z]', text))
    has_digit = bool(re.search('\\d', text))
    has_punct = bool(re.search('[^\\w\\s]', text))
    has_space = bool(re.search('\\s', text))
    has_upper = bool(re.search('[A-Z]', text))
    has_lower = bool(re.search('[a-z]', text))
    char_type_score = sum([has_alpha, has_digit, has_punct, has_space, has_upper, has_lower]) / 6.0
    unique_chars = len(set(text))
    entropy_score = min(1.0, unique_chars / 256.0)
    complexity = char_type_score * 0.4 + entropy_score * 0.6
    return round(complexity, 3)

@dataclass(frozen=True)
class TextStatsResult:
    size_bytes: int
    lines: int
    words: int
    complexity: float
    line_length_max: int
    line_length_min: int
    line_length_avg: float
    words_per_line_avg: float
    checksum: str

def _word_stats(text: str, line_count: int) -> tuple[int, float]:
    """Return word count and mean per line; line boundaries are whitespace."""
    words = len(text.split())
    return (words, round(words / line_count, 2) if line_count else 0.0)

def compute_text_stats(text: str) -> TextStatsResult:
    """Compute size/line/word/complexity metrics for *text*.

    Extracted from :func:`compute_file_stats` so string content (e.g. fetched
    web pages) can be scored the same way without touching the filesystem.
    """
    lines = text.splitlines()
    size_bytes = len(text.encode('utf-8'))
    num_lines = len(lines)
    num_words, words_per_line_avg = _word_stats(text, num_lines)
    complexity = _calculate_complexity(text)
    checksum = hashlib.sha256(text.encode('utf-8')).hexdigest()
    line_lengths = [len(line) for line in lines] if lines else [0]
    line_length_max = max(line_lengths)
    line_length_min = min(line_lengths)
    line_length_avg = round(sum(line_lengths) / len(line_lengths), 2)
    return TextStatsResult(
        size_bytes=size_bytes,
        lines=num_lines,
        words=num_words,
        complexity=complexity,
        line_length_max=line_length_max,
        line_length_min=line_length_min,
        line_length_avg=line_length_avg,
        words_per_line_avg=words_per_line_avg,
        checksum=checksum)

def compute_file_stats(path: Path, *, mode: FileStatsMode='full') -> FileStatsResult | MinimalFileStatsResult:
    """Compute full or minimal metrics for an existing regular file."""
    if mode not in ('full', 'minimal'):
        raise FileStatsError(f'Invalid mode {mode!r}; expected full or minimal.')
    raw_bytes = path.read_bytes()
    text = raw_bytes.decode('utf-8', errors='replace')
    stat = path.stat()
    modified = datetime.fromtimestamp(stat.st_mtime, tz=timezone.utc).isoformat()
    resolved_path = str(path.resolve())
    if mode == 'minimal':
        lines = len(text.splitlines())
        words, words_per_line_avg = _word_stats(text, lines)
        return MinimalFileStatsResult(
            path=resolved_path,
            size_bytes=len(raw_bytes),
            lines=lines,
            words=words,
            modified=modified,
            words_per_line_avg=words_per_line_avg)
    text_stats = asdict(compute_text_stats(text))
    text_stats['size_bytes'] = len(raw_bytes)
    created = datetime.fromtimestamp(stat.st_birthtime if hasattr(stat, 'st_birthtime')
                                     else stat.st_mtime, tz=timezone.utc).isoformat()
    accessed = datetime.fromtimestamp(stat.st_atime, tz=timezone.utc).isoformat()
    return FileStatsResult(path=resolved_path, created=created, modified=modified, accessed=accessed, **text_stats)

def _file_stats_one(item: FileStatsItem) -> FileStatsResult | MinimalFileStatsResult:
    file_path = Path(item.path)
    if not file_path.is_absolute():
        raise FileStatsError('Path must be absolute.')
    if not file_path.exists():
        raise FileStatsError(f'File not found: {file_path}')
    if not file_path.is_file():
        raise FileStatsError('Not a regular file.')
    return compute_file_stats(file_path, mode=item.mode)

def file_stats(items: list[FileStatsItem]) -> FileStatsBatchResult:
    """Compute file metrics for each absolute path in ``items``.

    Args:
        items: Files and their requested modes. Must be non-empty.

    Returns:
        FileStatsBatchResult: one result per file whose metrics could be computed, one error
        per failed file. Both modes return the path and the following metrics:
            size_bytes: File size in bytes.
            lines: Total number of lines.
            words: Total number of words (whitespace-split).
            modified: Last modification timestamp (ISO format, UTC).
            words_per_line_avg: Average words per line (rounded to 2 decimals).

        Full mode additionally returns:
            complexity: Data structure complexity score (0.0 to 1.0, based on character diversity).
            created: File creation timestamp (ISO format, UTC).
            accessed: Last access timestamp (ISO format, UTC).
            line_length_max: Longest line length in characters.
            line_length_min: Shortest line length in characters.
            line_length_avg: Average line length (rounded to 2 decimals).
            checksum: SHA256 checksum of file content.

    Raises:
        FileStatsError: If items is empty.

    Note:
        Binary files are decoded as UTF-8 with error replacement.
        Timestamps use fallback to mtime if birthtime not available (Linux).
    """
    if not items:
        raise FileStatsError("'items' must be a non-empty list.")
    results: list[FileStatsResult | MinimalFileStatsResult] = []
    errors: list[FileStatsItemError] = []
    for item in items:
        try:
            results.append(_file_stats_one(item))
        except FileStatsError as exc:
            errors.append(FileStatsItemError(path=item.path, error=str(exc)))
    return FileStatsBatchResult(results=results, errors=errors)

class FileStatsTool(ToolDefinition):
    name = 'file_stats'
    title = 'File stats'
    resultDescription = 'Both modes return the path, size in bytes, line and word counts, modification time (ISO 8601, UTC), and average words per line. Full mode also returns complexity (0.0–1.0), creation and access times, minimum/maximum/average line length, and a SHA-256 checksum.'
    description = 'Get full or minimal file metrics for a batch of items. ' + resultDescription
    _ITEM_PROPERTIES = {
        'path': {
            'type': 'string',
            'description': 'Absolute file path.'},
        'mode': {
            'type': 'string',
            'enum': [
                    'full',
                    'minimal'],
            'default': 'full',
            'description': 'Full metrics (default) or only basic metrics.'}}
    _ITEM_REQUIRED = ['path']
    _ITEMS_DESCRIPTION = 'Files to compute metrics for.'
    input_schema = batch_schema(_ITEM_PROPERTIES, _ITEM_REQUIRED, _ITEMS_DESCRIPTION)

    def handle(self, ctx: ToolContext) -> ToolResult:
        """Delegate to :func:`file_stats`, translating the MCP schema to/from the Python API."""

        def item_factory(it: dict[str, Any]) -> FileStatsItem:
            return FileStatsItem(path=it['path'], mode=it.get('mode', 'full'))
        return handle_batch_tool(ctx, item_factory, file_stats, FileStatsError, auto_approve=True)

def register_file_stats_tool(registry: ToolRegistry, functions: FunctionRegistry) -> None:
    registry.register(FileStatsTool())
    functions.register(file_stats)