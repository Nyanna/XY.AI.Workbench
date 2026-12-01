use crate::e::reconciler::Reconciler;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use std::cmp::PartialOrd;

impl Reconciler {
    pub(crate) fn pending(&self) -> bool {
        self.observer.current() > self.seen
    }
}
