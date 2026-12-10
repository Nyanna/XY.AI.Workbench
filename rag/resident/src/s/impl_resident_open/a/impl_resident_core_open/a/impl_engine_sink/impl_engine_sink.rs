use crate::a::abort_step::AbortStep;
use crate::g::chain_input::ChainInput;
use crate::o::engine::Engine;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::k::step_sink::StepSink;
use std::clone::Clone;
use std::convert::From;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;

impl<D, T, E, V, R, OE> Engine<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Clone + Send + Sync + 'static,
    V: AbortStep + From<EngineStep<D, E>> + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Sink that pushes follow-up steps into the Engine's operations queues.
    pub(crate) fn sink(&self) -> Arc<StepSink<D, E>> {
        self.wiring.sink()
    }
}
