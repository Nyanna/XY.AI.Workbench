#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::log_engine::LogEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use std::clone::Clone;
use std::option::Option::None;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

impl Probe {
    pub(crate) fn new(name: &str, queue: QueueKind, offers: &[ResourceKind], log: &LogEngine) -> Self {
        Self {
            name: name.to_string(),
            queue,
            offers: offers.to_vec(),
            log: Arc::clone(log),
            start_error: None,
            loaded: AtomicBool::new(false),
            activations: AtomicUsize::new(0),
            blocked: Mutex::new(false),
            wake: Condvar::new(),
        }
    }
}
