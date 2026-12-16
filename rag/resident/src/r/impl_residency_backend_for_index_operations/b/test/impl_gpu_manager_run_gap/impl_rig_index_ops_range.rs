use std::ops::RangeInclusive;
use crate::c::entry_set::EntrySet;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;
use std::iter::Iterator;
use std::vec::Vec;

impl RigIndexOps {
    pub(crate) fn range(&self, ids: RangeInclusive<u64>) -> EntrySet {
        set(&ids.collect::<Vec<_>>())
    }
}
