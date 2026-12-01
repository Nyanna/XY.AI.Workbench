use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::c::notification_topology::NotificationTopology;
use std::clone::Clone;
use std::convert::From;
use std::marker::Send;
use std::marker::Sync;

impl<D, T, E, V, R, OE> EngineWiring<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Wake-up for producers that push into an operations queue directly.
    fn notify_push(&self) {
        self.topology.notify_push();
    }
}
