use crate::b::subengine_notifier::SubengineNotifier;
use std::ops::Fn;

impl SubengineNotifier {
    pub(crate) fn notify_init_done(&self) {
        (self.wake)();
    }
}
