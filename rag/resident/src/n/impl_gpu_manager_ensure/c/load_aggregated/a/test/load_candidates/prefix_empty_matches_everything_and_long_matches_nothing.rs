use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::prefix::prefix;

#[test]
fn prefix_empty_matches_everything_and_long_matches_nothing() {
    let all = prefix(&[]);
    assert_eq!(all.len(), 1u128 << 64);
    assert!(all.contains(0) && all.contains(u64::MAX));
    assert!(prefix(& [0; 9]).is_empty());
    assert!(prefix(& [0xFF; 12]).is_empty());
}
