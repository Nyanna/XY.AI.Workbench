use crate::b::batch_info::BatchInfo;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::queue_kind::QueueKind;
use crate::a::task_id::TaskId;
use std::clone::Clone;
use std::option::Option;

/// Queue metadata of an operation. Immutable after the push.
#[derive(Clone, Debug)]
pub(crate) struct OpMeta {
    pub(crate) task_id: TaskId,
    pub(crate) priority: i32,
    pub(crate) queue: QueueKind,
    pub(crate) descriptor: OperationDescriptor,
    pub(crate) materialize: bool,
    /// `None` when planned; set from the payload before the push.
    pub(crate) batch: Option<BatchInfo>,
}
