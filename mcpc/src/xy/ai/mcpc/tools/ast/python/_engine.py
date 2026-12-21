"""``PythonEngine``: comment-preserving parse and ``unparse``-based serialisation/mutation.

Mutations edit the ``ast`` object graph in place and are re-serialised via
``unparse``.
"""
from __future__ import annotations
import ast
import io
import logging
from dataclasses import dataclass
from pathlib import Path
from typing import Any
import autopep8
from xy.ai.mcpc.tools.ast.base import AstError, Engine, Located, SEGMENT_MAX_CHARS, Tree, check_no_control_chars, id_segment
from xy.ai.mcpc.tools.ast.imports import ImportOutcome
from xy.ai.mcpc.tools.ast.python._comments import comments_to_annotations
from xy.ai.mcpc.tools.ast.python._imports import apply_python_imports
from xy.ai.mcpc.tools.ast.python._nodes import _DEF_TYPES, _IMPORT_TYPES, _StatementGroup, _decorators, _is_expandable
logger = logging.getLogger('xy.ai.mcpc.tools.ast.python')

@dataclass(frozen=True)
class _Shebang:
    source: str
    lineno = end_lineno = 1

def _read_shebang(source: str) -> _Shebang | None:
    if not source.startswith('#!'):
        return None
    line = io.StringIO(source, newline=None).readline()
    return _Shebang(line.rstrip('\n'))

def _module_docstring(module: ast.Module) -> ast.Expr | None:
    if module.body and hasattr(module.body[0], '_module_docstring_source'):
        return module.body[0]
    return None

class _FormattingUnparser(ast._Unparser):
    """``ast.unparse`` variant that reflows overlong single-line statements.

    ``ast.unparse`` always renders simple statements (assignments, returns,
    ...) on one line. Before writing a statement, it is unparsed in
    isolation (independent of the live buffer) to measure its real, final
    width at the current indent depth and, if too long, reformatted as a
    whole via autopep8. Compound statements (``if``/``def``/``class``/...)
    are left untouched: their own rendering already spans multiple lines,
    so the "single line" check naturally excludes them.
    """
    MAX_LINE_LENGTH = 120

    def _write_docstring_and_traverse_body(self, node):
        if isinstance(node, ast.Module) and (doc := _module_docstring(node)) is not None:
            self.fill(doc._module_docstring_source)
            self.traverse(node.body[1:])
        else:
            super()._write_docstring_and_traverse_body(node)

    def traverse(self, node):
        if isinstance(node, list) or not isinstance(node, ast.stmt):
            super().traverse(node)
            return
        rendered = ast.unparse(node)
        if '\n' in rendered:
            super().traverse(node)
            return
        indent = '    ' * self._indent
        if len(indent) + len(rendered) <= self.MAX_LINE_LENGTH:
            super().traverse(node)
            return
        formatted = self._fix_code(rendered, max(1, self.MAX_LINE_LENGTH - len(indent)), node)
        if formatted is None:
            super().traverse(node)
            return
        lines = formatted.split('\n')
        self.fill(lines[0])
        for line in lines[1:]:
            self.write('\n' + indent + line)

    def _fix_code(self, code: str, max_line_length: int, node: ast.AST) -> str | None:
        options = {'max_line_length': max_line_length, 'indent_size': 2}
        for aggressive in (2, 1, 0):
            try:
                return autopep8.fix_code(code, options={**options, 'aggressive': aggressive}).rstrip('\n')
            except Exception:
                continue
        logger.error('autopep8 failed to format node at line %s, col %s; leaving unformatted',
                     getattr(node, 'lineno', '?'), getattr(node, 'col_offset', '?'))
        return None

def _unparse(node: ast.AST) -> str:
    return _FormattingUnparser().visit(node)

class PythonEngine(Engine):
    """``ast``-based engine: comment-preserving parse, ``unparse`` serialisation."""
    name = 'python'
    validates_syntax = True

    def parse(self, source: str, path: Path | None=None) -> Tree:
        return Tree(self, self._parse_module(source, preserve_docstring=True), source, path)

    def _parse_module(self, source: str, *, preserve_docstring: bool=False) -> ast.Module:
        shebang = _read_shebang(source)
        prefix = ''
        literal = docstring_end = None
        try:
            original = ast.parse(source) if preserve_docstring else None
            if original is not None and ast.get_docstring(original, clean=False) is not None:
                doc = original.body[0]
                lines = io.StringIO(source, newline='').readlines()
                prefix = ''.join(lines[int(shebang is not None):doc.lineno - 1])
                end_line = lines[doc.end_lineno - 1]
                trailing = end_line.encode()[doc.end_col_offset:].decode()
                docstring_end = (doc.end_lineno, len(end_line) - len(trailing))
                literal = ast.get_source_segment(source, doc)
                if trailing.lstrip().startswith('#'):
                    literal += trailing.rstrip('\r\n')
            converted = comments_to_annotations(source, docstring_end=docstring_end)
            module = original if original is not None and converted == source else ast.parse(converted)
        except SyntaxError as exc:
            raise AstError(f'Syntax error: {exc.msg} (line {exc.lineno})') from exc
        module._shebang = shebang
        module._docstring_prefix = prefix
        if literal is not None:
            module.body[0]._module_docstring_source = literal
        return module

    def _parse_fragment(self, code: str) -> list[ast.stmt]:
        if code.startswith('#!'):
            raise AstError('A shebang is only allowed at the start of a module.')
        return self._parse_module(code).body

    def empty_tree(self, path: Path | None=None) -> Tree:
        return self.parse('', path)

    def serialize(self, tree: Tree) -> str:
        module = tree.raw
        shebang = module._shebang
        prefix = shebang.source + '\n' if shebang is not None else ''
        return prefix + module._docstring_prefix + _unparse(ast.fix_missing_locations(module))

    def validate(self, source: str) -> str | None:
        try:
            compile(source, '<validate>', 'exec')
        except SyntaxError as exc:
            return f'{exc.msg} (line {exc.lineno})'
        return None

    def _loc(self, tree, node, parent, index, name, nid, expandable=False) -> Located:
        if isinstance(node, _StatementGroup):
            node_type = node.kind
        elif isinstance(node, _Shebang):
            node_type = 'shebang'
        elif hasattr(node, '_module_docstring_source'):
            node_type = 'module_docstring'
        else:
            node_type = type(node).__name__
        return Located(
            tree=tree,
            node=node,
            parent=parent,
            index=index,
            node_id=nid,
            node_type=node_type,
            name=name,
            lineno=node.lineno,
            end_lineno=getattr(
                node,
                'end_lineno',
                node.lineno),
            parent_type=type(parent).__name__,
            expandable=expandable)

    def locate_all(self, tree: Tree) -> list[Located]:
        results: list[Located] = []

        def walk(container: ast.AST, path: str) -> None:
            used: dict[str, int] = {}
            body = getattr(container, 'body', [])
            i = 0
            if isinstance(container, ast.Module):
                if container._shebang is not None:
                    name = 'shebang'
                    nid = id_segment(name, -1, used)
                    results.append(self._loc(tree, container._shebang, container, -1, name, nid))
                if (doc := _module_docstring(container)) is not None:
                    name = 'module_docstring'
                    nid = id_segment(name, 0, used)
                    results.append(self._loc(tree, doc, container, 0, name, nid))
                    i = 1
            while i < len(body):
                node = body[i]
                if isinstance(node, _DEF_TYPES):
                    seg = id_segment(node.name, i, used)
                    nid = f'{path}.{seg}' if path else seg
                    results.append(self._loc(tree, node, container, i, node.name, nid, _is_expandable(node)))
                    walk(node, nid)
                    i += 1
                    continue
                start = i
                kind = 'imports' if isinstance(node, _IMPORT_TYPES) else 'statements'
                length = 0
                while i < len(body):
                    current = body[i]
                    if isinstance(current, _DEF_TYPES):
                        break
                    current_kind = 'imports' if isinstance(current, _IMPORT_TYPES) else 'statements'
                    if current_kind != kind:
                        break
                    piece = len(self.node_code(current))
                    if i > start and length + piece > SEGMENT_MAX_CHARS:
                        break
                    length += piece
                    i += 1
                group = _StatementGroup(container, start, i, kind)
                seg = id_segment(None, start, used, content=self.node_code(group))
                nid = f'{path}.{seg}' if path else seg
                results.append(self._loc(tree, group, container, start, None, nid))
        walk(tree.raw, '')
        return results

    def is_definition(self, node_type: str) -> bool:
        return node_type in ('FunctionDef', 'AsyncFunctionDef', 'ClassDef')

    def signature(self, node: Any, limit: int=80) -> str:
        if isinstance(node, (_StatementGroup, _Shebang)) or hasattr(node, '_module_docstring_source'):
            first_line = (self.node_code(node).splitlines() or [''])[0]
            return first_line if len(first_line) <= limit else first_line[:limit - 1] + '…'
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            keyword = 'async def' if isinstance(node, ast.AsyncFunctionDef) else 'def'
            returns = f' -> {ast.unparse(node.returns)}' if node.returns is not None else ''
            return f'{_decorators(node)}{keyword} {node.name}({ast.unparse(node.args)}){returns}:'
        if isinstance(node, ast.ClassDef):
            bases = [ast.unparse(b) for b in node.bases] + [f'{kw.arg}={ast.unparse(kw.value)}' for kw in node.keywords]
            bases_str = f'({', '.join(bases)})' if bases else ''
            return f'{_decorators(node)}class {node.name}{bases_str}:'
        first_line = ast.unparse(node).splitlines()[0]
        return first_line if len(first_line) <= limit else first_line[:limit - 1] + '…'

    def docstring(self, node: Any, limit: int=80) -> str | None:
        if not isinstance(node, (ast.Module, ast.ClassDef, *_DEF_TYPES)):
            return None
        doc = ast.get_docstring(node, clean=True)
        if doc is None:
            return None
        doc = ' '.join(doc.split())
        return doc if len(doc) <= limit else doc[:limit - 1] + '…'

    def node_code(self, node: Any) -> str:
        if isinstance(node, _Shebang):
            return node.source
        if hasattr(node, '_module_docstring_source'):
            return node._module_docstring_source
        if isinstance(node, _StatementGroup):
            return '\n'.join((_unparse(ast.fix_missing_locations(s)) for s in node.stmts))
        return _unparse(ast.fix_missing_locations(node))

    def _splice(self, parent: ast.AST, start: int, stop: int, code: str) -> int:
        check_no_control_chars(code)
        if isinstance(parent, ast.Module) and start == 0:
            fragment = self._parse_module(code, preserve_docstring=True)
            if fragment._shebang is not None and parent._shebang is not None:
                raise AstError('The module already has a shebang.')
            if start == stop and fragment.body and (_module_docstring(parent) is not None):
                raise AstError('Insert statements after the module docstring, not before it.')
            if fragment._shebang is not None:
                parent._shebang = fragment._shebang
            parent._docstring_prefix += fragment._docstring_prefix
            stmts = fragment.body
            count = len(stmts) + (fragment._shebang is not None)
        else:
            stmts = self._parse_fragment(code)
            count = len(stmts)
        parent.body[start:stop] = stmts
        return count

    def replace(self, loc: Located, code: str) -> None:
        node = loc.node
        if isinstance(node, _Shebang):
            check_no_control_chars(code)
            shebang = _read_shebang(code)
            if shebang is None or code.rstrip('\r\n') != shebang.source:
                raise AstError('Replace the shebang with a single line starting with #!.')
            loc.parent._shebang = shebang
        elif isinstance(node, _StatementGroup):
            self._splice(node.parent, node.start, node.stop, code)
        else:
            self._splice(loc.parent, loc.index, loc.index + 1, code)

    def insert(self, loc: Located, code: str, position: str) -> int:
        node = loc.node
        if isinstance(node, _Shebang):
            if position == 'before':
                raise AstError('Nothing can be inserted before the shebang.')
            index = 0
        elif isinstance(node, _StatementGroup):
            index = node.stop if position == 'after' else node.start
        else:
            offset = 1 if position == 'after' else 0
            index = loc.parent.body.index(node) + offset
        return self._splice(loc.parent, index, index, code)

    def delete(self, loc: Located) -> None:
        node = loc.node
        parent = loc.parent
        if isinstance(node, _Shebang):
            parent._shebang = None
            return
        if isinstance(node, _StatementGroup):
            del parent.body[node.start:node.stop]
        else:
            del parent.body[loc.index]
        if not parent.body and (not isinstance(parent, ast.Module)):
            parent.body.append(ast.Pass())

    def append(self, tree: Tree, code: str) -> int:
        stop = len(tree.raw.body)
        return self._splice(tree.raw, stop, stop, code)

    def apply_imports(self, tree: Tree, add: list[str], remove: list[str]) -> ImportOutcome:

        def parse(texts: list[str]) -> list[tuple[str, ast.Import | ast.ImportFrom]]:
            parsed = []
            for text in texts:
                check_no_control_chars(text)
                stmts = self._parse_fragment(text)
                if len(stmts) != 1 or not isinstance(stmts[0], _IMPORT_TYPES):
                    raise AstError(f'Not a single import statement: {text.strip()!r}')
                parsed.append((text.strip(), stmts[0]))
            return parsed
        return apply_python_imports(tree.raw.body, parse(add), parse(remove))
'# Shared instance; the Python engine is stateless.'
ENGINE = PythonEngine()