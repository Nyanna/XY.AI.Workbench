use crate::a::generation::Generation;
use crate::a::slot_kernel::SlotKernel;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Hit converted to segment generation, slot and the unchanged score.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HitLocation {
    pub(crate) generation: Generation,
    pub(crate) slot: SlotKernel,
    pub(crate) score: f32,
}

#[cfg(test)]
#[path = "test/hit_location.rs"]
mod tests;
