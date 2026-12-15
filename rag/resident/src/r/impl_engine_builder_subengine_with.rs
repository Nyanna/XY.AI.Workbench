use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use crate::n::engine_wiring::EngineWiring;
use crate::o::subengine_factory::SubengineFactory;
use crate::p::subengine_spec::SubengineSpec;
use std::convert::Into;
use std::marker::Send;
use std::marker::Sync;
use std::string::String;
use crate::p::subengine_spec::SubengineSpec::Factory;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Sub-engine created at `start` from the Engine's queues. `name` must equal `Subengine::name()`.
    pub(crate) fn subengine_with(
        mut self,
        name: impl Into<String>,
        f: SubengineFactory<D, T, E, V, R, OE>,
    ) -> Self {
        self.subengines.push(Factory(name.into(), f));
        self
    }
}
