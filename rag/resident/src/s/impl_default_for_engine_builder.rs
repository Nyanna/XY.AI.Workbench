use crate::q::engine_builder::EngineBuilder;
use std::default::Default;
use std::marker::Send;
use std::marker::Sync;

impl<D, T, E, V, R, OE> Default for EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    fn default() -> Self {
        Self::new()
    }
}
