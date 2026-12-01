use crate::g::chain_input::ChainInput;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;

impl<D, E> LateSink<D, E> {
    pub(crate) fn is_bound(&self) -> bool {
        self.inner.get().is_some()
    }
}
