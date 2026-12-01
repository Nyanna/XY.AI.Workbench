use crate::c::notification_topology::NotificationTopology;
use std::ops::Fn;

impl NotificationTopology {
    /// Called by producers after a push into an operations queue.
    pub(crate) fn notify_push(&self) {
        (self.wake)();
    }
}
