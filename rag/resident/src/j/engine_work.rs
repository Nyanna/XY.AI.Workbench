use crate::i::worker_loop::WorkerLoop;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct EngineWork {
    pub(crate) loops: Vec<Mutex<WorkerLoop>>,
}
