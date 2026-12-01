use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::vec::Vec;

impl QueueRegistrations {
    pub(crate) fn entries_of(&self, queue: QueueKind, kind: ResourceKind) -> Vec<Registration> {
        lock(&self.entries)
            .iter()
            .filter(|r| r.queue == queue && r.kind == kind)
            .cloned()
            .collect()
    }
}
