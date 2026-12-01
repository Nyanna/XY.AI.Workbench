use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;
use std::iter::Iterator;
use std::vec::Vec;

impl RigIndexOps {
    pub(crate) fn range(&self, ids: std::ops::RangeInclusive<u64>) -> EntrySet {
        set(&ids.collect::<Vec<_>>())
    }
}
