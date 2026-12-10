use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use crate::c::model_descriptor::ModelDescriptor;
use std::marker::Send;
use std::marker::Sync;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Required (at least one call). Validation happens in `start`.
    pub(crate) fn model(mut self, d: ModelDescriptor) -> Self {
        self.models.push(d);
        self
    }
}
