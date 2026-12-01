use std::sync::Condvar;
use std::sync::Mutex;

#[derive(Debug)]
pub(crate) struct CpuState {
    pub(crate) done: Mutex<bool>,
    pub(crate) cv: Condvar,
}
