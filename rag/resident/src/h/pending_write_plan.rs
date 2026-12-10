use crate::b::index_write_request::IndexWriteRequest;
use crate::g::resident_task_handle::ResidentTaskHandle;

/// A write plan waiting for its index write, together with the task it belongs to.
pub(crate) struct PendingWritePlan {
    pub(crate) request: IndexWriteRequest,
    pub(crate) task: ResidentTaskHandle,
}
