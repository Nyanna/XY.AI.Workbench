use crate::c::slot_move::SlotMove;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CompactionPlan {
    pub(crate) moves: Vec<SlotMove>,
    pub(crate) reclaimed_slots: u32,
}
