use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::a::result_kind::ResultKind;
use crate::c::task_result::TaskResult;

#[test]
fn kind_and_names() {
    let cases = [
        (TaskResult::Embeddings(vec![]), ResultKind::Embeddings, "embeddings"),
        (TaskResult::EntryRefs(vec![]), ResultKind::EntryRefs, "entry_refs"),
        (TaskResult::Hits(vec![]), ResultKind::Hits, "hits"),
        (TaskResult::Scores(vec![]), ResultKind::Scores, "scores"),
    ];
    for (r, k, n) in cases {
        assert_eq!(r.kind(), k);
        assert_eq!(k.name(), n);
    }
}
