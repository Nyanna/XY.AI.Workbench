use crate::k::step_sink::StepSink;
use std::sync::Arc;
use std::sync::OnceLock;

/// Sink that can be handed out before the Engine exists and bound afterwards.
pub(crate) struct LateSink<D, E> {
    pub(crate) inner: Arc<OnceLock<Arc<StepSink<D, E>>>>,
}
