use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::a::wake_wake::WakeWake;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;

impl NotificationTopology {
    /// Creates `subengines` handles (may be 0), index = sub-engine id.
    pub(crate) fn new(subengines: usize, wake: WakeWake) -> Self {
        let notifiers = (0..subengines)
            .map(|_| SubengineNotifier::new(Arc::clone(&wake)))
            .collect();
        Self { notifiers, wake }
    }
}

#[cfg(test)]
#[path = "test/impl_notification_topology_new.rs"]
mod tests;
