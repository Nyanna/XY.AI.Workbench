use crate::a::abort_step::AbortStep;
use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;

impl<D, E> AbortStep for EngineStep<D, E> {
    fn abort_step(&mut self) -> bool {
        self.step.abort()
    }
}
