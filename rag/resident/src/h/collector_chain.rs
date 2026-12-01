use crate::f::chain_kind::ChainKind;
use crate::g::slot_chain::SlotChain;
use crate::f::step_output::StepOutput;
use crate::a::task_id::TaskId;
use std::clone::Clone;

/// Cloneable handle on the shared result slot. Clones share the same slot.
#[derive(Clone)]
pub(crate) struct CollectorChain {
    pub(crate) slot: SlotChain,
    pub(crate) kind: ChainKind,
    pub(crate) task_id: TaskId,
    pub(crate) texts: usize,
}
