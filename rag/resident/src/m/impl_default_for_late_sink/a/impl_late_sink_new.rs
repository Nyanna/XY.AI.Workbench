use crate::g::chain_input::ChainInput;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use std::sync::Arc;
use std::sync::OnceLock;

impl<D, E> LateSink<D, E> {
    pub(crate) fn new() -> Self {
        Self {
            inner: Arc::new(OnceLock::new()),
        }
    }
}
