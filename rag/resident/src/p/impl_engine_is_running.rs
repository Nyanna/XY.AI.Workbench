use crate::a::abort_step::AbortStep;
use crate::a::closed_gate::ClosedGate;
use crate::o::engine::Engine;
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
    pub(crate) fn is_running(&self) -> bool {
        !self.gate.is_closed()
    }
}
