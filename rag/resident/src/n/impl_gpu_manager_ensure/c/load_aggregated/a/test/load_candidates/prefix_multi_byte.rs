use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::prefix::prefix;

#[test]
fn prefix_multi_byte() {
    let set = prefix(&[0x01, 0x02]);
    let lo = 0x0102u64 << 48;
    assert_eq!(set.len(), 1u128 << 48);
    assert!(set.contains(lo) && set.contains(lo | 0xFFFF_FFFF_FFFF));
    assert!(! set.contains(lo - 1) && ! set.contains(lo + (1 << 48)));
}
