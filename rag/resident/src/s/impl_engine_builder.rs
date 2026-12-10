use crate::a::abort_step::AbortStep;
use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::l::engine_step::EngineStep;
use std::clone::Clone;
use std::convert::From;
use std::marker::Send;
use std::marker::Sync;

impl<D, T, E, V, R, OE> Engine<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: AbortStep + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    fn builder() -> EngineBuilder<D, T, E, V, R, OE> {
        EngineBuilder::new()
    }
}
