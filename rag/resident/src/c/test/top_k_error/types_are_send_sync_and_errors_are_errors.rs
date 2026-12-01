use crate::a::hit_topk::HitTopk;
use crate::c::range_scorer::RangeScorer;
use crate::b::top_k::TopK;
use crate::c::top_k_error::TopKError;
#[cfg(test)]
use crate::c::top_k_error::tests::is_send_sync::is_send_sync;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_sync_and_errors_are_errors() {
    is_send_sync::<HitTopk>();
    is_send_sync::<TopK>();
    is_send_sync::<RangeScorer>();
    is_send_sync::<TopKError>();
    fn is_error<E: std::error::Error + Send + Sync>() {}
    is_error::<TopKError>();
}
