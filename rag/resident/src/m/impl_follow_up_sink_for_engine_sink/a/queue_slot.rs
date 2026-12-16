use crate::a::queue_kind::QueueKind;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;

pub(crate) fn queue_slot(kind: QueueKind) -> usize {
    match kind {
        Cpu => 0,
        Gpu => 1,
        Shared => 2,
    }
}
