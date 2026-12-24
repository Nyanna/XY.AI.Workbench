"""Generic tree-sitter back-ends for every non-Python language/format.

Split into :mod:`xy.ai.mcpc.tools.ast.generic._engine` (the universal
:class:`TreeSitterEngine`, exposing a grammar's native structure as-is) and
per-language overrides such as :mod:`xy.ai.mcpc.tools.ast.generic._css`; the
Java, Rust and Markdown back-ends live in :mod:`xy.ai.mcpc.tools.ast.rpc`.
This module re-exports the package's public
surface, dispatches a language symbol to its engine, and hands out the
whole-file :class:`~xy.ai.mcpc.tools.ast.generic._text.PlainTextEngine`
fallback (via :func:`fallback_engine`) for extensions no grammar covers.
"""
from __future__ import annotations
from xy.ai.mcpc.tools.ast.base import Engine
from xy.ai.mcpc.tools.ast.generic._bash import BashEngine
from xy.ai.mcpc.tools.ast.generic._css import CssEngine
from xy.ai.mcpc.tools.ast.generic._engine import GenericEngine, TreeSitterEngine
from xy.ai.mcpc.tools.ast.generic._html import HtmlEngine
from xy.ai.mcpc.tools.ast.generic._javascript import JavaScriptEngine
from xy.ai.mcpc.tools.ast.generic._text import PlainTextEngine
from xy.ai.mcpc.tools.ast.rpc._java import JavaEngine
from xy.ai.mcpc.tools.ast.rpc._markdown import MarkdownEngine
from xy.ai.mcpc.tools.ast.rpc._rust import RustEngine
from xy.ai.mcpc.tools.ast.generic._xml import XmlEngine
from xy.ai.mcpc.tools.ast.generic._yaml import YamlEngine
from collections.abc import Callable
from xy.ai.mcpc.tools.tool_context import AppEnvironment
__all__ = [
    'TreeSitterEngine',
    'GenericEngine',
    'BashEngine',
    'CssEngine',
    'HtmlEngine',
    'JavaEngine',
    'JavaScriptEngine',
    'RustEngine',
    'MarkdownEngine',
    'PlainTextEngine',
    'XmlEngine',
    'YamlEngine',
    'language_for_extension',
    'get_engine',
    'fallback_engine']
'#: File extension -> ``tree_sitter_language_pack`` language identifier.'
EXT_LANGUAGE = {
    '.json': 'json',
    '.jsonl': 'json',
    '.yaml': 'yaml',
    '.yml': 'yaml',
    '.toml': 'toml',
    '.xml': 'xml',
    '.html': 'html',
    '.htm': 'html',
    '.css': 'css',
    '.scss': 'css',
    '.md': 'markdown',
    '.markdown': 'markdown',
    '.js': 'javascript',
    '.jsx': 'javascript',
    '.mjs': 'javascript',
    '.cjs': 'javascript',
    '.ts': 'typescript',
    '.tsx': 'tsx',
    '.go': 'go',
    '.rs': 'rust',
    '.java': 'java',
    '.c': 'c',
    '.h': 'c',
    '.cpp': 'cpp',
    '.cc': 'cpp',
    '.cxx': 'cpp',
    '.hpp': 'cpp',
    '.hh': 'cpp',
    '.cs': 'csharp',
    '.rb': 'ruby',
    '.php': 'php',
    '.sh': 'bash',
    '.bash': 'bash',
    '.sql': 'sql',
    '.lua': 'lua',
    '.scala': 'scala',
    '.kt': 'kotlin',
    '.hs': 'haskell',
    '.ex': 'elixir',
    '.exs': 'elixir',
    '.dockerfile': 'dockerfile'}

def language_for_extension(ext: str) -> str | None:
    return EXT_LANGUAGE.get(ext.lower())
'#: Language symbol -> dedicated Engine subclass; anything absent here falls'
'#: back to the universal :class:`TreeSitterEngine`.'
_ENGINE_CLASSES: dict[str,
                      Callable[[],
                               Engine]] = {'markdown': lambda: MarkdownEngine(environment=AppEnvironment.current),
                                           'java': JavaEngine,
                                           'rust': RustEngine,
                                           'yaml': YamlEngine,
                                           'css': CssEngine,
                                           'html': HtmlEngine,
                                           'javascript': JavaScriptEngine,
                                           'xml': XmlEngine,
                                           'bash': BashEngine}
_ENGINES: dict[str, Engine] = {}

def get_engine(symbol: str) -> Engine:
    engine = _ENGINES.get(symbol)
    if engine is None:
        engine_cls = _ENGINE_CLASSES.get(symbol)
        engine = engine_cls() if engine_cls else GenericEngine(symbol)
        _ENGINES[symbol] = engine
    return engine
_FALLBACK_ENGINE = PlainTextEngine()

def fallback_engine() -> PlainTextEngine:
    """Whole-file engine used when no tree-sitter grammar claims the extension."""
    return _FALLBACK_ENGINE