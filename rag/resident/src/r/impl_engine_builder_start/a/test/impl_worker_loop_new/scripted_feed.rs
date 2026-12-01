use crate::g::iteration_outcome::IterationOutcome;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_worker_loop_new::tests::log_worker::LogWorker;
use std::boxed::Box;
use std::marker::Send;
use std::ops::FnMut;
use std::option::Option;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct ScriptedFeed {
    pub(crate) name: &'static str,
    pub(crate) log: LogWorker,
    pub(crate) script: Vec<IterationOutcome>,
    pub(crate) calls: Arc<AtomicUsize>,
    pub(crate) on_call: Option<Box<dyn FnMut() + Send>>,
}
