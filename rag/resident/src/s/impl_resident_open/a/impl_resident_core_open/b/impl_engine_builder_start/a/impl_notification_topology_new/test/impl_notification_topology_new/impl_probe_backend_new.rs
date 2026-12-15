use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::probe_backend::ProbeBackend;
use std::option::Option;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::vec::Vec;

impl ProbeBackend {
    pub(crate) fn new(gate: Option<Arc<(Mutex<bool>, Condvar)>>, panic: bool) -> Arc<Self> {
        Arc::new(Self {
            threads: Mutex::new(Vec::new()),
            gate,
            panic,
        })
    }
}
