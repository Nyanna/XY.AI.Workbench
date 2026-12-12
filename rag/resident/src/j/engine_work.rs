use crate::a::resource_kind::ResourceKind;
use crate::i::worker_loop::WorkerLoop;
use std::option::Option;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct EngineWork {
    pub(crate) loops: Vec<Mutex<WorkerLoop>>,
    pub(crate) gpu_idle: Option<Mutex<Vec<ResourceKind>>>,
}
