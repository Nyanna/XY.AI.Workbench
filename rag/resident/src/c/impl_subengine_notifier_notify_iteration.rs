use crate::b::subengine_notifier::SubengineNotifier;
use std::ops::Fn;

impl SubengineNotifier {
    /// Wakes only if `progress` is true.
    pub(crate) fn notify_iteration(&self, progress: bool) {
        if progress {
            (self.wake)();
        }
    }
}
