use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::c::task_result::TaskResult;
use std::ops::Index;
use std::option::Option::Some;
use crate::c::task_result::TaskResult::EntryRefs;
use crate::c::task_result::TaskResult::Scores;

#[test]
fn accessors_match_only_own_variant() {
    let r = Scores(vec![1.0]);
    assert_eq!(r.as_scores(), Some(& [1.0f32] [..]));
    assert!(r.as_embeddings().is_none());
    assert!(r.as_entry_refs().is_none());
    assert!(r.as_hits().is_none());
    let r = EntryRefs(vec![EntryId(1)]);
    assert_eq!(r.as_entry_refs(), Some(& [EntryId(1)] [..]));
    assert!(r.as_scores().is_none());
}
