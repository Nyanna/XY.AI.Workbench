use crate::a::generation::Generation;
use crate::a::slot_kernel::SlotKernel;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HitResolveError {
    SlotOutOfRange,
    StaleGeneration,
    MissingMapping { generation: Generation, slot: SlotKernel },
}

#[cfg(test)]
#[path = "test/hit_resolve_error.rs"]
mod tests;
