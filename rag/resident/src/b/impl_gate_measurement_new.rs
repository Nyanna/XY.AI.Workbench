use crate::a::gate_measurement::GateMeasurement;
use std::sync::Condvar;
use std::sync::Mutex;

impl GateMeasurement {
    pub(crate) fn new() -> Self {
        GateMeasurement {
            busy: Mutex::new(false),
            freed: Condvar::new(),
        }
    }
}
