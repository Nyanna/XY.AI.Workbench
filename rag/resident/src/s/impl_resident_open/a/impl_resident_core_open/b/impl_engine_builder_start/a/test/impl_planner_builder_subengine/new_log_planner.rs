#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::log_planner::LogPlanner;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) fn new_logPlanner() -> LogPlanner {
    Arc::new(Mutex::new(Vec::new()))
}
