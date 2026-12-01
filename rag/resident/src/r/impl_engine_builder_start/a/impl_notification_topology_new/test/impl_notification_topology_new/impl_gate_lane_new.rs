#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::gate_lane::GateLane;
use std::sync::Condvar;
use std::sync::Mutex;

impl GateLane {
    pub(crate) fn new() -> Self {
        GateLane {
            open: Mutex::new(false),
            cv: Condvar::new(),
        }
    }
}
