use crate::e::abort::Abort;
use crate::d::abort_cause::AbortCause;
use crate::q::impl_index_operations_load::a::impl_index_operations_load_with_retry::a::attempt_index::AttemptIndex;
use crate::a::evict_key::EvictKey;
use crate::b::eviction_decision::EvictionDecision;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::m::gpu_manager::GpuManager;
use crate::d::index::Index;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use log::info;
use std::ops::FnMut;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result;
use std::sync::Arc;
use crate::a::index_op_error::IndexOpError::Transfer;

impl IndexOperations {
    pub(crate) fn load_with_retry<R>(
        &self,
        index: &Arc<dyn Index>,
        op: &mut impl FnMut(&Arc<dyn Index>, &LoadedQueue) -> Result<R, IndexOpError>,
    ) -> Result<R, IndexOpError> {
        let first = self.attempt(index, op);
        let Some(requested) = first.exhausted else {
            return first.result;
        };
        let outcome = self.gpu.make_room(requested)?;
        if let Some(abort) = outcome.aborted {
            return Err(
                Transfer(
                    format!(
                        "eviction aborted at segment {}: {:?}", abort.key.0, abort.cause
                    ),
                ),
            );
        }
        info!(
            "index_ops: made room for {requested} bytes by evicting {} segments, retrying",
            outcome.decisions.len()
        );
        self.attempt(index, op).result
    }
}
