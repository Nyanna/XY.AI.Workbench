use crate::a::load_policy::LoadPolicy;
use crate::a::mib_arenas::MIBArenas;
use std::default::Default;

#[test]
fn policy_defaultsLoad() {
    let p = LoadPolicy::default();
    assert_eq!(p.density_threshold(), 0.12);
    assert_eq!(p.segment_bytes(), 64 * MIBArenas);
    assert_eq!(p.direct_map_max_bytes(), 64 * 1024);
}
