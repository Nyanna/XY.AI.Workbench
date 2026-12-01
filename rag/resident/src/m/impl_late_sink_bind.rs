use crate::g::chain_input::ChainInput;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::k::step_sink::StepSink;
use std::sync::Arc;

impl<D, E> LateSink<D, E> {
    /// `false`: already bound; the first binding stays.
    pub(crate) fn bind(&self, sink: Arc<StepSink<D, E>>) -> bool {
        self.inner.set(sink).is_ok()
    }
}
