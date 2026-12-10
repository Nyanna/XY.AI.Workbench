use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::log_planner::LogPlanner;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use std::option::Option;
use std::string::String;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct MockEngine {
    pub(crate) name: String,
    pub(crate) caps: Vec<(QueueKind, CapabilitySet)>,
    pub(crate) offers: Vec<ResourceKind>,
    pub(crate) loaded: AtomicBool,
    pub(crate) start_error: Option<String>,
    pub(crate) activate_error: Option<String>,
    pub(crate) log: LogPlanner,
    pub(crate) starts: AtomicUsize,
    pub(crate) activations: AtomicUsize,
}
