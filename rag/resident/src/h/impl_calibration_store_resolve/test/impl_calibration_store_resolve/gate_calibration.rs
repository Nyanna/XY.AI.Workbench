use std::sync::Condvar;
use std::sync::Mutex;

pub(crate) struct GateCalibration {
    pub(crate) open: Mutex<bool>,
    pub(crate) cv: Condvar,
}
