use crate::g::iteration_outcome::IterationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::log_worker::LogWorker;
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
