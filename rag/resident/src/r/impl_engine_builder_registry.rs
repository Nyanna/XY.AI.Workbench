use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use crate::e::model_registry::ModelRegistry;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;
use std::sync::Arc;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Optional. Default: `ModelRegistry::with_builtin()`.
    fn registry(mut self, r: Arc<ModelRegistry>) -> Self {
        self.registry = Some(r);
        self
    }
}
