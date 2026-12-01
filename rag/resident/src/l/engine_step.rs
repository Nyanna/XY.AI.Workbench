use crate::j::engine_payload::EnginePayload;
use crate::k::step_sink::StepSink;
use std::sync::Arc;

/// Queue value of the reference path: the step together with the sink that continues its chain.
pub(crate) struct EngineStep<D, E> {
    pub(crate) step: EnginePayload<D, E>,
    pub(crate) sink: Arc<StepSink<D, E>>,
}
