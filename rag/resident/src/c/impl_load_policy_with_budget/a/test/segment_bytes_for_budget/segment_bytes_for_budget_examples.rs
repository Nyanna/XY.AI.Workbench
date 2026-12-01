use crate::a::mib_arenas::MIBArenas;
use crate::c::impl_load_policy_with_budget::a::segment_bytes_for_budget::segment_bytes_for_budget;

#[test]
fn segment_bytes_for_budget_examples() {
    assert_eq!(segment_bytes_for_budget(0), 4 * MIBArenas);
    assert_eq!(segment_bytes_for_budget(u64::MAX), 256 * MIBArenas);
    assert_eq!(segment_bytes_for_budget(100 * MIBArenas), 12 * MIBArenas);
    assert_eq!(segment_bytes_for_budget(32 * MIBArenas), 4 * MIBArenas);
    assert_eq!(segment_bytes_for_budget(1024 * MIBArenas), 128 * MIBArenas);
    assert_eq!(segment_bytes_for_budget(2048 * MIBArenas), 256 * MIBArenas);
}
