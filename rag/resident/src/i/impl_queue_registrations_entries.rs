use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::vec::Vec;

impl QueueRegistrations {
    /// Snapshot in registration order.
    pub(crate) fn entries(&self, queue: QueueKind) -> Vec<Registration> {
        lock(&self.entries).iter().filter(|r| r.queue == queue).cloned().collect()
    }
}
