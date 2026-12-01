use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::d::index::Index;
use crate::a::stamp::Stamp;
use crate::c::verdict::Verdict;
use crate::d::judge_consistency::judgeConsistency;

pub(crate) fn check(index: &dyn Index, held: &EntryIdentity) -> Verdict {
    judgeConsistency(held, index.stamp(held.id))
}
