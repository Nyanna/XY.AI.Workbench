"""Bash tree-sitter engine: statements merged into runs, compound commands kept.

A shell script's top level is a flat list with one tree-sitter node per line
(assignment, command, comment), which the universal :class:`GenericEngine`
would expose as one address each. This engine reuses its sibling merge -
consecutive simple statements become unnamed ``statements`` runs, split at
blank lines and at the size budget - and only tells it what must stay
addressable on its own: function definitions and compound commands
(``if``/``for``/``while``/``case``). It also merges *inside* the bodies of
compound commands that are too large to be a leaf, but never an ``if``/
``elif`` condition into the commands that follow it.
"""
from __future__ import annotations
from typing import Any
from xy.ai.mcpc.tools.ast.generic._engine import GenericEngine
__all__ = ['BashEngine']
'#: Statements that keep their own address (and name, for functions).'
_BASH_UNIT_TYPES = frozenset({'function_definition', 'if_statement', 'for_statement',
                             'c_style_for_statement', 'while_statement', 'case_statement'})
'#: Containers whose own statement list is merged like the top level.'
_BASH_BLOCK_TYPES = frozenset({'compound_statement', 'do_group', 'if_statement', 'elif_clause', 'else_clause'})

class BashEngine(GenericEngine):
    """Tree-sitter Bash: runs of simple statements, definitions/compounds alone."""

    def __init__(self) -> None:
        super().__init__('bash')

    def _is_unit(self, node: Any, parent: Any=None) -> bool:
        if node.type in _BASH_UNIT_TYPES or node.named_children:
            return True
        if parent is not None and hasattr(parent, 'children_by_field_name'):
            '# An if/elif condition must not be merged into the body behind it.'
            return any((cond.start_byte == node.start_byte and cond.end_byte ==
                       node.end_byte for cond in parent.children_by_field_name('condition')))
        return False

    def _merges_children(self, unit: Any) -> bool:
        return unit.type in _BASH_BLOCK_TYPES