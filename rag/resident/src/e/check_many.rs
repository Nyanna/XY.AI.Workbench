use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::d::index::Index;
use crate::a::stamp::Stamp;
use crate::c::verdict::Verdict;
use crate::d::judge_consistency::judgeConsistency;
use std::iter::Iterator;
use std::vec::Vec;

/// One `stamps()` snapshot for all; results follow the order of `held`.
pub(crate) fn check_many(index: &dyn Index, held: &[EntryIdentity]) -> Vec<Verdict> {
    if held.is_empty() {
        return Vec::new();
    }
    let snapshot = index.stamps();
    held.iter()
        .map(|h| {
            let current = snapshot
                .binary_search_by_key(&h.id, |(id, _)| *id)
                .ok()
                .map(|at| snapshot[at].1);
            judgeConsistency(h, current)
        })
        .collect()
}
