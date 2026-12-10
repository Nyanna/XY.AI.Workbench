use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::prefix::prefix;

#[test]
fn prefix_top_byte_includes_u64_max() {
    let set = prefix(&[0xFF]);
    assert!(set.contains(u64::MAX));
    assert!(set.contains(0xFF00_0000_0000_0000));
    assert!(! set.contains(0xFEFF_FFFF_FFFF_FFFF));
    assert_eq!(set.len(), 1u128 << 56);
}
