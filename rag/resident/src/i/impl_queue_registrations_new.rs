use crate::h::queue_registrations::QueueRegistrations;
use std::default::Default;

impl QueueRegistrations {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}
