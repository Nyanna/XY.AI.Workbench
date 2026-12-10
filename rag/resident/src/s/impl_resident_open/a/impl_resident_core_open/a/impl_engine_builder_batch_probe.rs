use crate::a::abort_step::AbortStep;
use crate::b::batch_info::BatchInfo;
use crate::k::batch_probe::BatchProbe;
use crate::g::chain_input::ChainInput;
use crate::q::engine_builder::EngineBuilder;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Optional. Sets `OpMeta::batch` of follow-up steps from their payload; without it the
    /// planned metadata is pushed unchanged.
    pub(crate) fn batch_probe(mut self, f: BatchProbe<D, E>) -> Self {
        self.batch_probe = Some(f);
        self
    }
}
