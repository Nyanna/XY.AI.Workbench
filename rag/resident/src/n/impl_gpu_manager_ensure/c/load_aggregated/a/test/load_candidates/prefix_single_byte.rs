use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::prefix::prefix;

#[test]
fn prefix_single_byte() {
    let set = prefix(&[0x12]);
    let (lo, hi) = (0x1200_0000_0000_0000u64, 0x12FF_FFFF_FFFF_FFFFu64);
    assert_eq!(set, EntrySet::from_ranges([lo..hi + 1]));
    assert_eq!(set.len(), 1u128 << 56);
    assert!(set.contains(lo) && set.contains(hi));
    assert!(! set.contains(lo - 1) && ! set.contains(hi + 1));
}
