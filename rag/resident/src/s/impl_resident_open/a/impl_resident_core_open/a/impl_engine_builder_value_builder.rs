use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use crate::j::value_builder::ValueBuilder;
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
    pub(crate) fn value_builder(mut self, v: Arc<dyn ValueBuilder<D, T, E, V>>) -> Self {
        self.values = Some(v);
        self
    }
}
