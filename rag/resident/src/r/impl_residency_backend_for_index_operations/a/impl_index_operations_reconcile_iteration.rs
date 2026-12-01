use crate::d::index::Index;
use crate::f::index_manager::IndexManager;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::b::manager_error::ManagerError;
use crate::b::settle_index::settleIndex;
use log::warn;
use std::convert::Into;
use std::ops::FnOnce;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl IndexOperations {
    pub(crate) fn reconcile_iteration<R>(
        &self,
        op: impl FnOnce(&Arc<dyn Index>, &LoadedQueue) -> Result<R, IndexOpError>,
    ) -> Result<R, IndexOpError> {
        let cycle = self
            .manager
            .run_cycle(
                "reconcile",
                |index| {
                    let outcome = op(index, &self.queue);
                    let published = self.publish_pending();
                    settleIndex(outcome, published)
                },
            );
        match cycle {
            Ok(result) => result,
            Err(e) => {
                if let Err(publish_error) = self.publish_pending() {
                    warn!("index_ops: publication without an index: {publish_error}");
                }
                Err(e.into())
            }
        }
    }
}
