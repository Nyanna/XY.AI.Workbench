use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::lock::lock;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;

impl QueueRegistrations {
    /// Inserts a registration or replaces the one with the same key in place.
    pub(crate) fn upsert(&self, reg: Registration) {
        let mut all = lock(&self.entries);
        match all.iter_mut().find(|r| r.same_key(&reg)) {
            Some(slot) => *slot = reg,
            None => all.push(reg),
        }
    }
}
