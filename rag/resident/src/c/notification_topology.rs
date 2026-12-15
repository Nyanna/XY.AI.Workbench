use crate::b::subengine_notifier::SubengineNotifier;
use crate::a::wake_wake::WakeWake;
use std::vec::Vec;

pub(crate) struct NotificationTopology {
    pub(crate) notifiers: Vec<SubengineNotifier>,
    pub(crate) wake: WakeWake,
}

#[cfg(test)]
#[path = "test/notification_topology.rs"]
mod tests;
