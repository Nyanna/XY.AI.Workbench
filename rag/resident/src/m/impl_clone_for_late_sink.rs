use crate::g::chain_input::ChainInput;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use std::clone::Clone;
use std::sync::Arc;

impl<D, E> Clone for LateSink<D, E> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}
