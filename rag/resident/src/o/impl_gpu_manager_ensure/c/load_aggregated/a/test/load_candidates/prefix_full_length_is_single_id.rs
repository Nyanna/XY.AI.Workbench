use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ids::ids;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::prefix::prefix;

#[test]
fn prefix_full_length_is_single_id() {
    assert_eq!(ids(& prefix(& [0xFF; 8])), vec![u64::MAX]);
    assert_eq!(ids(& prefix(& [0x00; 8])), vec![0]);
    assert_eq!(ids(& prefix(& [0, 0, 0, 0, 0, 0, 1, 2])), vec![0x0102]);
}
