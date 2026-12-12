"""Item outcome building blocks shared by the node-addressed ``ast_*`` mutation tools."""
from __future__ import annotations
from dataclasses import dataclass
from typing import Any
from xy.ai.mcpc.tools.ast.imports import ImportCheckedBatchResult, ImportOutcome, import_entry
from xy.ai.mcpc.tools.results import E, R, ItemError
from itertools import groupby
__all__ = ['node_key', 'edit_payload', 'NodeError', 'NodeEditBatchResult']

def node_key(path: str, id: str | None) -> dict[str, Any]:
    return {'path': path} if id is None else {'path': path, 'id': id}

def edit_payload(*, id: str | None=None, new_id: str | None=None, imports: ImportOutcome | None=None, **extra: Any) -> dict[str, Any]:
    out: dict[str, Any] = {k: v for k, v in extra.items() if v is not None}
    if new_id is not None and new_id != id:
        out['new_id'] = new_id
    if (entry := import_entry(imports)) is not None:
        out['imports'] = entry
    return out

@dataclass(frozen=True)
class NodeError(ItemError):
    """Error for one node-addressed item; ``path`` and ``id`` are mirrored exactly as given."""
    path: str
    id: str | None

    def key(self) -> dict[str, Any]:
        return node_key(self.path, self.id)

class NodeEditBatchResult(ImportCheckedBatchResult[R, E]):

    def render_results(self, rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
        merged: list[dict[str, Any]] = []
        for path, group in groupby(rows, lambda row: row['path'] if row.keys() == {'path', 'id'} else None):
            run = list(group)
            if path is not None and len(run) > 1:
                ids = list(dict.fromkeys((row['id'] for row in run)))
                merged.append(run[0] if len(ids) == 1 else {'path': path, 'ids': ids})
            else:
                merged.extend(run)
        return merged