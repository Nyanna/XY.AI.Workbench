use crate::q::impl_index_operations_load::a::impl_index_operations_load_with_retry::a::attempt_index::AttemptIndex;
use crate::d::index::Index;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::b::settle_index::settleIndex;
use crate::a::index_op_error::IndexOpError::ArenaExhausted;
use std::ops::FnMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result;
use std::sync::Arc;

impl IndexOperations {
    pub(crate) fn attempt<R>(
        &self,
        index: &Arc<dyn Index>,
        op: &mut impl FnMut(&Arc<dyn Index>, &LoadedQueue) -> Result<R, IndexOpError>,
    ) -> AttemptIndex<R> {
        let outcome = op(index, &self.queue);
        let exhausted = match &outcome {
            Err(ArenaExhausted { requested, .. }) => Some(*requested),
            _ => None,
        };
        let published = self.publish_pending();
        AttemptIndex {
            result: settleIndex(outcome, published),
            exhausted,
        }
    }
}
