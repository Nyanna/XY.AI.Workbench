use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn allEnsure(count: u64) -> EntrySet {
    let wanted: Vec<u64> = (1..=count).collect();
    set(&wanted)
}
