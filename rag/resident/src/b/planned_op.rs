use crate::a::queue_kind::QueueKind;

pub(crate) struct PlannedOp<O, V> {
    pub(crate) kind: QueueKind,
    pub(crate) meta: O,
    pub(crate) values: V,
}
