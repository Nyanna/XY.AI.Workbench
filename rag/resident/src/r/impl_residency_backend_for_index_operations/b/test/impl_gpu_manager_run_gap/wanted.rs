use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn wanted(count: u64) -> EntrySet {
    let list: Vec<u64> = (1..=count).collect();
    set(&list)
}
