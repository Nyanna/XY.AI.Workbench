use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::h::expansion_control::ExpansionControl;
use std::clone::Clone;
use std::convert::From;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;

impl<D, T, E, V, R, OE> EngineWiring<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Expansion control the feed steps report their iterations to.
    fn expansion_control(&self) -> Arc<ExpansionControl> {
        Arc::clone(&self.control)
    }
}
