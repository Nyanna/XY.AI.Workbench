use crate::g::chain_input::ChainInput;
use crate::j::engine_payload::EnginePayload;
use crate::a::follow_up_sink::FollowUpSink;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use log::warn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl<D, E> FollowUpSink<OpMeta, EnginePayload<D, E>> for LateSink<D, E> {
    fn submit(&self, placement: Option<OpMeta>, payload: EnginePayload<D, E>) {
        match self.inner.get() {
            Some(sink) => sink.submit(placement, payload),
            None => log::warn!("late sink: not bound, follow-up step dropped"),
        }
    }
}
