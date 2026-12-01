use std::sync::Condvar;
use std::sync::Mutex;

/// Admits one measurement call at a time without holding a mutex while the call runs.
pub(crate) struct GateMeasurement {
    pub(crate) busy: Mutex<bool>,
    pub(crate) freed: Condvar,
}
