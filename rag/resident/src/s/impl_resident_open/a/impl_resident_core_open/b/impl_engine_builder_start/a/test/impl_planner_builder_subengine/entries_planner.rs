#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::log_planner::LogPlanner;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

pub(crate) fn entriesPlanner(log: &LogPlanner) -> Vec<String> {
    log.lock().unwrap().clone()
}
