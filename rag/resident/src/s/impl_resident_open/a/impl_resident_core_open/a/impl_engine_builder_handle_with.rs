use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use crate::n::engine_wiring::EngineWiring;
use crate::o::handle_factory::HandleFactory;
use crate::j::subengine_handle::SubengineHandle;
use crate::p::subengine_spec::SubengineSpec::HandleFactory as SubengineSpecHandleFactory;
use std::convert::Into;
use std::marker::Send;
use std::marker::Sync;
use std::string::String;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Sub-engine handle created at `start` from the Engine's queues. `name` must equal the
    /// name of the handle's sub-engine.
    pub(crate) fn handle_with(
        mut self,
        name: impl Into<String>,
        f: HandleFactory<D, T, E, V, R, OE>,
    ) -> Self {
        self.subengines.push(SubengineSpecHandleFactory(name.into(), f));
        self
    }
}
