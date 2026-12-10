#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::log_planner::LogPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::entries_planner::entriesPlanner;
use std::iter::Iterator;

pub(crate) fn count(log: &LogPlanner, suffix: &str) -> usize {
    entriesPlanner(log).iter().filter(|e| e.contains(suffix)).count()
}
