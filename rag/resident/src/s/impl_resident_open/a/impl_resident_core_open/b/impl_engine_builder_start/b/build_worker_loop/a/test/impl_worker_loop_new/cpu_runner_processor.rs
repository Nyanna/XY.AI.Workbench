#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::observation::Observation;
use std::sync::Mutex;
use std::sync::mpsc;

pub(crate) struct CpuRunnerProcessor {
    pub(crate) events: mpsc::Sender<Observation>,
    pub(crate) resume: Mutex<mpsc::Receiver<()>>,
}
