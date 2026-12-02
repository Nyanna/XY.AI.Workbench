use crate::t::index_write_request::IndexWriteRequest;
use crate::t::resident_engine_types::ResidentTaskHandle;

/// A write plan waiting for its index write, together with the task it belongs to.
pub(crate) struct PendingWritePlan {
    pub(crate) request: IndexWriteRequest,
    pub(crate) task: ResidentTaskHandle,
}
