use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::From;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;

impl<D, T, E, V, R, OE> EngineWiring<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Notifier of the configured sub-engine `name`.
    fn notifier(&self, name: &str) -> Option<SubengineNotifier> {
        let index = self.names.iter().position(|n| n == name)?;
        self.topology.notifier(index)
    }
}
