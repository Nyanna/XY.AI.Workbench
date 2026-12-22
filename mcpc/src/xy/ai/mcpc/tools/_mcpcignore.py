"""Visibility filter based on ``.mcpcignore`` files.

A ``.mcpcignore`` is an *allow list* in ``.gitignore`` syntax with inverted meaning:
a matching pattern *allows* a path, a negated pattern (``!pattern``) *excludes* it.
A pattern covers a directory and everything below it, but not its siblings. A trailing
slash is ignored: files and directories are not told apart. What is not allowed behaves as if it did not exist.

Within one file deny beats allow beats no match, regardless of order. Every
``.mcpcignore`` in the chain of parent directories is a filter of its own: a path is
visible only if all of them allow it, so a deeper file can narrow but never widen.
Directories without a file are no filter. Without any file in the chain a built-in
default applies: everything except paths containing one of
:data:`DEFAULT_EXCLUDED_DIRS`, judged on the full absolute path.

:func:`is_excluded` is a shortcut for directory walks: only an explicitly excluded
directory can be skipped. A directory that is merely not allowed (``src`` above an
allowed ``src/resident``) must still be entered.

State is cached lazily and re-checked at most every :data:`CHECK_INTERVAL_SECONDS`.
A configuration whose file was removed stays in the chain and contributes no rules.
"""
from __future__ import annotations
import hashlib
import os
import re
import threading
import time
from pathlib import Path
from random import getrandbits
from pathspec import PathSpec
from collections.abc import Callable
__all__ = [
    'CHECK_INTERVAL_SECONDS',
    'DEFAULT_EXCLUDED_DIRS',
    'IGNORE_FILE_NAME',
    'IgnoreConfiguration',
    'ignore_for',
    'is_allowed',
    'is_excluded']
IGNORE_FILE_NAME = '.mcpcignore'
CHECK_INTERVAL_SECONDS = 5.0
_MAX_ABSENT_CACHE = 8192
_MAX_REGISTRY = 1024
_MAX_EXTENDED_REGISTRY = 256
_MAX_RESULT_CACHE = 4096
_NEVER = float('-inf')
DEFAULT_EXCLUDED_DIRS = (
    '.git',
    '.hg',
    '.svn',
    '__pycache__',
    '.mypy_cache',
    '.pytest_cache',
    '.ruff_cache',
    '.tox',
    '.venv',
    'venv',
    'node_modules',
    '.idea',
    '.vscode',
    'dist',
    'build',
    '.cache')
_NAMED_GROUP = re.compile('\\(\\?P<[^>]+>')

def _matcher(lines: list[str]) -> Callable[[str], object] | None:
    """One ``match`` callable for all patterns of ``lines``, or ``None`` if there are none.

    pathspec tries pattern by pattern through several Python frames. Its compiled regexes are
    merged into a single alternation instead; group names are dropped as they must be unique.
    """
    regexes = [pattern.regex for pattern in PathSpec.from_lines(
        'gitwildmatch', lines).patterns if pattern.include is not None and pattern.regex is not None]
    if not regexes:
        return None
    try:
        return re.compile('|'.join(('(?:' + _NAMED_GROUP.sub('(?:', regex.pattern) + ')' for regex in regexes))).match
    except re.error:
        return lambda relative: any((regex.match(relative) for regex in regexes))

class _Rules:
    """The rules of one file, split into allow and deny patterns (gitwildmatch, full relative path)."""

    def __init__(self, lines: list[str]) -> None:
        allow: list[str] = []
        deny: list[str] = []
        '# a trailing slash is dropped: files and directories are not told apart'
        for line in lines:
            if line.startswith('!'):
                deny.append(line[1:].rstrip('/'))
            else:
                allow.append(line.rstrip('/'))
        self._allow = _matcher(allow)
        self._deny = _matcher(deny)

    def verdict(self, relative: str) -> bool | None:
        """False if any deny rule matches, else True if any allow rule matches, else None."""
        deny = self._deny
        if deny is not None and deny(relative):
            return False
        allow = self._allow
        if allow is not None and allow(relative):
            return True
        return None
_DEFAULT_EXCLUDED = frozenset(DEFAULT_EXCLUDED_DIRS)
_POSIX = os.sep == '/'

def _default_denied(target: str) -> bool:
    """The built-in default on the normalized absolute path: some component is a default excluded name."""
    return not _DEFAULT_EXCLUDED.isdisjoint(target.split(os.sep))
if _POSIX:

    def _parent_dir(path: str) -> str:
        """``os.path.dirname`` for normalized absolute paths (the root is its own parent)."""
        return path[:path.rfind('/')] or '/'
else:
    _parent_dir = os.path.dirname

class _RuleChain:
    __slots__ = ('id', 'directory', 'prefix', 'rules', 'parent', 'has_rules')

    def __init__(self, chain_id: int, directory: str, prefix: str, rules: _Rules | None, parent: _RuleChain | None) -> None:
        self.id = chain_id
        self.directory = directory
        self.prefix = prefix
        self.rules = rules
        self.parent = parent
        self.has_rules = rules is not None or (parent is not None and parent.has_rules)

    def verdict(self, path: str, strict: bool) -> bool | None:
        parent = self.parent
        verdict = parent.verdict(path, strict) if parent is not None else None
        if verdict is False:
            return False
        rules = self.rules
        if rules is None or path == self.directory or (not path.startswith(self.prefix)):
            return verdict
        relative = path[len(self.prefix):]
        if not _POSIX:
            relative = relative.replace(os.sep, '/')
        own = rules.verdict(relative)
        if own is None:
            return False if strict else verdict
        return own

class IgnoreConfiguration:
    """The rules of one ``.mcpcignore`` file plus delegation to its parent configuration.

    Paths are evaluated lexically (no filesystem access, symlinks are not followed).
    """

    def __init__(self, directory: str | os.PathLike[str], extra_lines: tuple[str, ...]=(), base: IgnoreConfiguration | None=None) -> None:
        self._dir = os.path.abspath(directory)
        self.directory = Path(self._dir)
        self._prefix = self._dir if self._dir.endswith(os.sep) else self._dir + os.sep
        self._file = os.path.join(self._dir, IGNORE_FILE_NAME)
        self._lock = threading.Lock()
        self._rules: _Rules | None = None
        self._lines: list[str] | None = None
        self._stamp: tuple[int, int] | None = None
        self._id = getrandbits(64)
        self._checked = _NEVER
        self._state: tuple[_RuleChain, dict[str, bool], dict[str, bool]] | None = None
        self._extra_lines = extra_lines
        self._base = base

    def _reload_if_changed(self) -> None:
        try:
            stat = os.stat(self._file)
            stamp: tuple[int, int] | None = (stat.st_mtime_ns, stat.st_size)
        except OSError:
            stamp = None
        if stamp == self._stamp:
            return
        self._id = getrandbits(64)
        if stamp is None:
            self._rules = None
            self._lines = None
            self._stamp = None
            return
        try:
            with open(self._file, encoding='utf-8-sig') as handle:
                lines = handle.read().splitlines()
            self._rules = _Rules(lines)
            self._lines = lines
            self._stamp = stamp
        except (OSError, ValueError):
            '# Keep previous rules; if there were none, fail closed.'
            if self._rules is None:
                self._rules = _Rules(['!*'])
                self._lines = ['!*']
            self._stamp = stamp

    def _refresh(self, now: float) -> None:
        with self._lock:
            if now - self._checked < CHECK_INTERVAL_SECONDS:
                return
            if self._base is None:
                self._reload_if_changed()
            else:
                self._base._refresh(now)
                if self._state is None or self._stamp != self._base._stamp:
                    self._id = getrandbits(64)
                    self._stamp = self._base._stamp
                    lines = [*(self._base._lines or ()), *self._extra_lines]
                    self._rules = _Rules(lines) if lines else None
            above = _parent_dir(self._dir)
            parent = None if above == self._dir else _ignore_for(above, now)
            parent_chain = None
            if parent is not None:
                if now - parent._checked >= CHECK_INTERVAL_SECONDS:
                    parent._refresh(now)
                parent_state = parent._state
                assert parent_state is not None
                parent_chain = parent_state[0]
            chain_id = hash((self._id, 0 if parent_chain is None else parent_chain.id))
            if self._state is None or chain_id != self._state[0].id:
                '# Misses use the rule snapshot belonging to their result caches.'
                chain = _RuleChain(chain_id, self._dir, self._prefix, self._rules, parent_chain)
                self._state = (chain, {}, {})
            self._checked = now

    def _cached(self, target: str, now: float, excluded: bool) -> bool:
        if now - self._checked >= CHECK_INTERVAL_SECONDS:
            self._refresh(now)
        state = self._state
        assert state is not None
        chain, allowed_cache, excluded_cache = state
        cache = excluded_cache if excluded else allowed_cache
        try:
            return cache[target]
        except KeyError:
            pass
        if not chain.has_rules:
            result = _default_denied(target) == excluded
        elif excluded:
            result = chain.verdict(target, False) is False
        else:
            result = chain.verdict(target, True) is True
        with self._lock:
            if len(cache) >= _MAX_RESULT_CACHE and target not in cache:
                cache.clear()
            cache[target] = result
        return result

    def is_allowed(self, path: str | os.PathLike[str]) -> bool:
        """Whether ``path`` (file or directory alike) is visible: every file in the chain must allow it."""
        return self._cached(os.path.abspath(path), time.monotonic(), False)

    def is_excluded(self, directory: str | os.PathLike[str]) -> bool:
        """Whether ``directory`` is explicitly excluded, so that nothing below it can be visible."""
        return self._cached(os.path.abspath(directory), time.monotonic(), True)
'# Reads are lock-free (single dict operations); every mutation holds _registry_lock.'
_registry: dict[str, IgnoreConfiguration] = {}
_absent: dict[str, float] = {}
_extended_registry: dict[tuple[str, str], IgnoreConfiguration] = {}
_registry_lock = threading.Lock()

def _prune_registry() -> None:
    """Drops configurations whose file is gone, or all of them if that frees nothing.

    The file checks run outside the registry lock.
    """
    with _registry_lock:
        snapshot = list(_registry.items())
    gone = [(d, c) for d, c in snapshot if not os.path.isfile(c._file)]
    with _registry_lock:
        for directory, configuration in gone:
            if _registry.get(directory) is configuration:
                del _registry[directory]
        if len(_registry) >= _MAX_REGISTRY:
            _registry.clear()
        _extended_registry.clear()

def _level(directory: str, now: float) -> IgnoreConfiguration | None:
    """The configuration of exactly this directory, or ``None`` (re-checked after the interval)."""
    known = _registry.get(directory)
    if known is not None:
        return known
    checked = _absent.get(directory)
    if checked is not None and now - checked < CHECK_INTERVAL_SECONDS:
        return None
    if os.path.isfile(os.path.join(directory, IGNORE_FILE_NAME)):
        if len(_registry) >= _MAX_REGISTRY:
            _prune_registry()
        with _registry_lock:
            _absent.pop(directory, None)
            known = _registry.get(directory)
            if known is None:
                known = _registry[directory] = IgnoreConfiguration(directory)
            return known
    with _registry_lock:
        if len(_absent) >= _MAX_ABSENT_CACHE:
            _absent.clear()
        _absent[directory] = now
    return None

def _content_hash(extra: tuple[str, ...]) -> str:
    return hashlib.sha256('\n'.join(extra).encode('utf-8')).hexdigest()

def _extended(configuration: IgnoreConfiguration, extra: tuple[str, ...]) -> IgnoreConfiguration:
    """Extended variant of *configuration* with *extra* allow lines appended."""
    key = (configuration._dir, _content_hash(extra))
    known = _extended_registry.get(key)
    if known is not None:
        return known
    if len(_extended_registry) >= _MAX_EXTENDED_REGISTRY:
        with _registry_lock:
            _extended_registry.clear()
    with _registry_lock:
        known = _extended_registry.get(key)
        if known is None:
            known = IgnoreConfiguration(configuration._dir, extra, configuration)
            _extended_registry[key] = known
        return known

def _ignore_for(base: str, now: float) -> IgnoreConfiguration | None:
    """``ignore_for`` for an already normalized absolute directory."""
    current = base
    while True:
        configuration = _registry.get(current)
        if configuration is None:
            checked = _absent.get(current)
            if checked is None or now - checked >= CHECK_INTERVAL_SECONDS:
                configuration = _level(current, now)
        if configuration is not None:
            return configuration
        above = _parent_dir(current)
        if above == current:
            return None
        current = above

def ignore_for(directory: str | os.PathLike[str]) -> IgnoreConfiguration | None:
    """First configuration at or above ``directory``, or ``None`` if there is no ``.mcpcignore``."""
    return _ignore_for(os.path.abspath(directory), time.monotonic())

def is_allowed(path: str | os.PathLike[str], extra_rules: list[str] | tuple[str, ...] | None=None) -> bool:
    """Whether ``path`` (a file or a directory, no difference) is visible."""
    target = os.path.abspath(path)
    now = time.monotonic()
    configuration = _ignore_for(_parent_dir(target), now)
    if configuration is None:
        return not _default_denied(target)
    if extra_rules:
        configuration = _extended(configuration, tuple(extra_rules))
    return configuration._cached(target, now, False)

def is_excluded(directory: str | os.PathLike[str], extra_rules: list[str] | tuple[str, ...] | None=None) -> bool:
    """Whether ``directory`` is explicitly excluded (see module docstring); a shortcut for directory walks."""
    target = os.path.abspath(directory)
    now = time.monotonic()
    configuration = _ignore_for(_parent_dir(target), now)
    if configuration is None:
        return _default_denied(target)
    if extra_rules:
        configuration = _extended(configuration, tuple(extra_rules))
    return configuration._cached(target, now, True)