use crate::j::engine_payload::EnginePayload;
use crate::k::step_sink::StepSink;
use std::sync::Arc;
use crate::e::pending_embedding::PendingEmbedding;
use std::boxed::Box;
use std::option::Option;
use std::option::Option::None;
/// Queue value of the reference path: the step together with the sink that continues its chain.
pub(crate) struct EngineStep<D, E> {
    pub(crate) step: EnginePayload<D, E>,
    pub(crate) sink: Arc<StepSink<D, E>>,
    pub(crate) embedding: Option<Box<PendingEmbedding>>,
}
impl<D, E> EngineStep<D, E> {
    pub(crate) fn new(step: EnginePayload<D, E>, sink: Arc<StepSink<D, E>>) -> Self {
        Self {
            step,
            sink,
            embedding: None,
        }
    }
}
