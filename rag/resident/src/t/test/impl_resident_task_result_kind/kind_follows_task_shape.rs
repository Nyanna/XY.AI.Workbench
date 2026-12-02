use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::search_task::search_task;
use crate::t::resident_fixtures::write_request::write_request;
use crate::t::task_result_kind::TaskResultKind;

#[test]
fn kind_follows_task_shape() {
    assert_eq!(
        embed_task(&["a"], None).result_kind(384),
        TaskResultKind::Embeddings { dim: 384 }
    );
    assert_eq!(
        embed_task(&["a"], Some(write_request(1))).result_kind(384),
        TaskResultKind::EntryRefs
    );
    assert_eq!(search_task(1).result_kind(384), TaskResultKind::Hits);
}
