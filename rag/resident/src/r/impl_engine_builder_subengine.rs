use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use crate::f::subengine::Subengine;
use crate::p::subengine_spec::SubengineSpec;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;
use crate::p::subengine_spec::SubengineSpec::Ready;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Prebuilt sub-engine (the caller wired its queues). It contributes no feed steps.
    pub(crate) fn subengine(mut self, s: Arc<dyn Subengine>) -> Self {
        self.subengines.push(Ready(s));
        self
    }
}
