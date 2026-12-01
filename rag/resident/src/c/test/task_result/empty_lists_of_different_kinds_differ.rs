use crate::b::hit_result::HitResult;
use crate::c::task_result::TaskResult;

#[test]
fn empty_lists_of_different_kinds_differ() {
    assert_ne!(TaskResult::Embeddings(vec![]), TaskResult::Scores(vec![]));
    assert_eq!(TaskResult::Hits(vec![]), TaskResult::Hits(vec![]));
}
