use crate::a::queue_kind::QueueKind;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct TestPlannerProcessor {
    pub(crate) kinds: Vec<QueueKind>,
    pub(crate) fail: bool,
    pub(crate) calls: AtomicUsize,
}
