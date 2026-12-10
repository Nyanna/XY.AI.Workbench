use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::log_planner::LogPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use std::clone::Clone;
use std::option::Option::None;
use std::string::ToString;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

impl MockEngine {
    pub(crate) fn new(name: &str, queue: QueueKind, offers: &[ResourceKind], log: &LogPlanner) -> Self {
        Self {
            name: name.to_string(),
            caps: vec![(queue, CapabilitySet::new())],
            offers: offers.to_vec(),
            loaded: AtomicBool::new(false),
            start_error: None,
            activate_error: None,
            log: log.clone(),
            starts: AtomicUsize::new(0),
            activations: AtomicUsize::new(0),
        }
    }
}
