use crate::g::slot_chain::SlotChain;
use crate::i::start_chain::a::step_factory::StepFactory;
use crate::b::task_context::TaskContext;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) struct ChainPlan<O, E> {
    pub(crate) steps: Vec<StepFactory<O, E>>,
    pub(crate) context: Arc<TaskContext<E>>,
    pub(crate) slot: SlotChain,
}
