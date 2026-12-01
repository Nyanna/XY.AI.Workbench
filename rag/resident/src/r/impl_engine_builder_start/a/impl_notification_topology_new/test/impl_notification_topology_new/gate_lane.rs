use std::sync::Condvar;
use std::sync::Mutex;

pub(crate) struct GateLane {
    pub(crate) open: Mutex<bool>,
    pub(crate) cv: Condvar,
}
