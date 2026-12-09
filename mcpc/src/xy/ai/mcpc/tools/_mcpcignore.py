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
import os
import re
import threading
import time
from pathlib import Path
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

class IgnoreConfiguration:
    """The rules of one ``.mcpcignore`` file plus delegation to its parent configuration.

    Paths are evaluated lexically (no filesystem access, symlinks are not followed).
    Internally everything is a normalized absolute ``str``; ``directory`` is the only ``Path``.
    """

    def __init__(self, directory: str | os.PathLike[str]) -> None:
        self._dir = os.path.abspath(directory)
        self.directory = Path(self._dir)
        self._prefix = self._dir if self._dir.endswith(os.sep) else self._dir + os.sep
        self._file = os.path.join(self._dir, IGNORE_FILE_NAME)
        self._lock = threading.Lock()
        self._rules: _Rules | None = None
        self._stamp: tuple[int, int] | None = None
        self._last_check = _NEVER
        self._parent: IgnoreConfiguration | None = None
        self._parent_checked = _NEVER
    '# -- lazy state ---------------------------------------------------------'
    '# Both refreshes are double-checked: the common case takes no lock. The timestamp is'
    '# written only after the new state is in place, so a concurrent reader either sees the'
    '# complete old state or waits for the lock; it never sees a half-initialized one.'

    def _current_rules(self, now: float) -> _Rules | None:
        """Own rules; re-reads the file if (mtime, size) changed, checked at most every 5 s."""
        if now - self._last_check >= CHECK_INTERVAL_SECONDS:
            with self._lock:
                if now - self._last_check >= CHECK_INTERVAL_SECONDS:
                    self._reload_if_changed()
                    self._last_check = now
        return self._rules

    def _reload_if_changed(self) -> None:
        try:
            stat = os.stat(self._file)
            stamp: tuple[int, int] | None = (stat.st_mtime_ns, stat.st_size)
        except OSError:
            stamp = None
        if stamp == self._stamp:
            return
        '# file removed: stay in the hierarchy, contribute nothing'
        if stamp is None:
            self._rules = None
            self._stamp = None
            return
        try:
            with open(self._file, encoding='utf-8-sig') as handle:
                lines = handle.read().splitlines()
            self._rules = _Rules(lines)
            self._stamp = stamp
        except (OSError, ValueError):
            '# unreadable/invalid: fail closed and retry at the next check. Keep the'
            '# previous rules; if there were none, deny everything below this directory.'
            if self._rules is None:
                self._rules = _Rules(['!*'])
            self._stamp = stamp

    def _parent_configuration(self, now: float) -> IgnoreConfiguration | None:
        """Nearest configuration above this one; searched again at most every 5 s."""
        if now - self._parent_checked >= CHECK_INTERVAL_SECONDS:
            with self._lock:
                if now - self._parent_checked >= CHECK_INTERVAL_SECONDS:
                    above = _parent_dir(self._dir)
                    self._parent = None if above == self._dir else _ignore_for(above, now)
                    self._parent_checked = now
        return self._parent
    '# -- evaluation ---------------------------------------------------------'

    def _has_rules(self, now: float) -> bool:
        if self._current_rules(now) is not None:
            return True
        parent = self._parent_configuration(now)
        return parent is not None and parent._has_rules(now)

    def _verdict(self, path: str, strict: bool, now: float) -> bool | None:
        """Parent first. ``strict``: a file with rules that neither allows nor denies the path counts as denying it.

        Without ``strict`` only explicit denials yield False; None means no file had an opinion.
        """
        parent = self._parent_configuration(now)
        verdict = parent._verdict(path, strict, now) if parent is not None else None
        if verdict is False:
            return False
        rules = self._current_rules(now)
        if rules is None:
            return verdict
        if path == self._dir or not path.startswith(self._prefix):
            return verdict
        relative = path[len(self._prefix):]
        if not _POSIX:
            relative = relative.replace(os.sep, '/')
        own = rules.verdict(relative)
        if own is None:
            return False if strict else verdict
        return own

    def _allowed(self, target: str, now: float) -> bool:
        if not self._has_rules(now):
            return not _default_denied(target)
        return self._verdict(target, True, now) is True

    def _excluded(self, target: str, now: float) -> bool:
        if not self._has_rules(now):
            return _default_denied(target)
        return self._verdict(target, False, now) is False

    def is_allowed(self, path: str | os.PathLike[str]) -> bool:
        """Whether ``path`` (file or directory alike) is visible: every file in the chain must allow it."""
        return self._allowed(os.path.abspath(path), time.monotonic())

    def is_excluded(self, directory: str | os.PathLike[str]) -> bool:
        """Whether ``directory`` is explicitly excluded, so that nothing below it can be visible."""
        return self._excluded(os.path.abspath(directory), time.monotonic())
'# Reads are lock-free (single dict operations); every mutation holds _registry_lock.'
_registry: dict[str, IgnoreConfiguration] = {}
_absent: dict[str, float] = {}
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

def is_allowed(path: str | os.PathLike[str]) -> bool:
    """Whether ``path`` (a file or a directory, no difference) is visible."""
    target = os.path.abspath(path)
    now = time.monotonic()
    configuration = _ignore_for(_parent_dir(target), now)
    if configuration is None:
        return not _default_denied(target)
    return configuration._allowed(target, now)

def is_excluded(directory: str | os.PathLike[str]) -> bool:
    """Whether ``directory`` is explicitly excluded (see module docstring); a shortcut for directory walks."""
    target = os.path.abspath(directory)
    now = time.monotonic()
    configuration = _ignore_for(_parent_dir(target), now)
    if configuration is None:
        return _default_denied(target)
    return configuration._excluded(target, now)