use crate::b::addon_error::AddonError;
use crate::a::enqueue_error::EnqueueError;
use crate::i::text_query_fn::a::similarity_job::SimilarityJob;
use crate::a::stage_addons::StageAddons;
use crate::i::text_query_fn::a::text_query::text_query::TextQuery;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncAddons() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<EnqueueError>();
    assert_send_sync::<SimilarityJob>();
    assert_send_sync::<StageAddons>();
    assert_send_sync::<AddonError>();
    assert_send_sync::<TextQuery>();
}
