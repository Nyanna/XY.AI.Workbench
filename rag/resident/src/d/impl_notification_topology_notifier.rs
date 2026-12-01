use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;
use std::option::Option;

impl NotificationTopology {
    pub(crate) fn notifier(&self, index: usize) -> Option<SubengineNotifier> {
        self.notifiers.get(index).cloned()
    }
}
