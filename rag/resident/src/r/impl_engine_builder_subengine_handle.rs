use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use crate::j::subengine_handle::SubengineHandle;
use crate::p::subengine_spec::SubengineSpec;
use std::marker::Send;
use std::marker::Sync;
use crate::p::subengine_spec::SubengineSpec::ReadyHandle;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Prebuilt sub-engine together with its feed steps and lane routing.
    fn subengine_handle(mut self, h: SubengineHandle) -> Self {
        self.subengines.push(ReadyHandle(h));
        self
    }
}
