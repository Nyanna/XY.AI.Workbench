use crate::m::impl_communication_slot_complete::a::resolved_hit::ResolvedHit;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SlotOutput {
    pub(crate) hits: Vec<ResolvedHit>,
    pub(crate) report: SlotReport,
}

#[cfg(test)]
#[path = "test/slot_output.rs"]
mod tests;
