#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::log_engine::LogEngine;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use std::option::Option;
use std::string::String;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct Probe {
    pub(crate) name: String,
    pub(crate) queue: QueueKind,
    pub(crate) offers: Vec<ResourceKind>,
    pub(crate) log: LogEngine,
    pub(crate) start_error: Option<String>,
    pub(crate) loaded: AtomicBool,
    pub(crate) activations: AtomicUsize,
    pub(crate) blocked: Mutex<bool>,
    pub(crate) wake: Condvar,
}
