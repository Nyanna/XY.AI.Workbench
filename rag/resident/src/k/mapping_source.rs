use crate::j::mapping_snapshot::MappingSnapshot;
use crate::a::structure_hold::StructureHold;
use std::boxed::Box;
use std::marker::Send;
use std::marker::Sync;

/// Implemented by the manager.
pub(crate) trait MappingSource: Send + Sync {
    fn snapshot(&self) -> MappingSnapshot;
    fn lock_structure(&self) -> Box<dyn StructureHold + '_>;
    /// Reclaims deferred-freed memory whose work is complete; returns the number of regions.
    fn reclaim_deferred(&self) -> usize;
}
