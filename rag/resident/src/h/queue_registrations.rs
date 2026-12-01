use crate::g::registration::Registration;
use std::default::Default;
use std::sync::Mutex;
use std::vec::Vec;

/// Registrations of all queues, shared between all sub-engines.
#[derive(Default)]
pub(crate) struct QueueRegistrations {
    pub(crate) entries: Mutex<Vec<Registration>>,
}
