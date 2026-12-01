use std::thread::JoinHandle;
use std::vec::Vec;

pub(crate) struct StopState {
    pub(crate) handles: Vec<JoinHandle<()>>,
    pub(crate) started: bool,
    pub(crate) done: bool,
}
