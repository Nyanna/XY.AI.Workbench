use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use crate::h::task_resolver::TaskResolver;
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
    pub(crate) fn task_resolver(mut self, r: Arc<dyn TaskResolver<D, T, E>>) -> Self {
        self.resolver = Some(r);
        self
    }
}
