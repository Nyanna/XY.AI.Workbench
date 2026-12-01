use std::sync::Condvar;
use std::sync::Mutex;

pub(crate) struct GateKernel {
    pub(crate) entered: (Mutex<bool>, Condvar),
    pub(crate) release: (Mutex<bool>, Condvar),
}
