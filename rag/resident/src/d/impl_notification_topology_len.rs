use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;

impl NotificationTopology {
    pub(crate) fn len(&self) -> usize {
        self.notifiers.len()
    }
}
