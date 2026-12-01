use crate::c::notification_topology::NotificationTopology;
use crate::b::subengine_notifier::SubengineNotifier;

impl NotificationTopology {
    pub(crate) fn is_empty(&self) -> bool {
        self.notifiers.is_empty()
    }
}
