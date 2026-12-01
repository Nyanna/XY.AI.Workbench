use crate::a::stamp::Stamp;
use std::sync::Condvar;
use std::sync::Mutex;

/// Monotonic level signal carrying the current max stamp.
pub(crate) struct StampSignal {
    pub(crate) value: Mutex<Stamp>,
    pub(crate) changed: Condvar,
}
