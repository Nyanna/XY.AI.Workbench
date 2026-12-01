use crate::b::batch_info::BatchInfo;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::a::queue_kind::QueueKind;
use crate::a::task_id::TaskId;
use std::clone::Clone;
use std::option::Option::None;

pub(crate) fn make_meta(
    task_id: TaskId,
    priority: i32,
    queue: QueueKind,
    op: &PlannedOperation,
    materialize: bool,
) -> OpMeta {
    OpMeta {
        task_id,
        priority,
        queue,
        descriptor: op.descriptor().clone(),
        materialize,
        batch: None,
    }
}
