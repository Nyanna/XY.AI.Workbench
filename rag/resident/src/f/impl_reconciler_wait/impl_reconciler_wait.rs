use crate::e::reconciler::Reconciler;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::option::Option::Some;
use std::time::Duration;

impl Reconciler {
    /// Blocks until an unseen signal is pending (`true`) or the index is gone (`false`).
    /// Does not acknowledge.
    pub(crate) fn wait(&mut self) -> bool {
        let mut probe = self.observer.clone();
        loop {
            if !self.alive() {
                return false;
            }
            if self.observer.current() > self.seen {
                return true;
            }
            if let Some(stamp) = probe.wait_newer(Some(WAIT_SLICE)) {
                if stamp > self.seen {
                    return true;
                }
            }
        }
    }
}

pub(crate) const WAIT_SLICE: Duration = Duration::from_millis(100);
