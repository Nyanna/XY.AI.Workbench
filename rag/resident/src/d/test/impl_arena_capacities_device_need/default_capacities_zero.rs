use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use std::default::Default;

#[test]
fn default_capacities_zero() {
    let c = ArenaCapacities::default();
    for k in ArenaKind::ALL {
        assert_eq!(c.get(k), 0);
    }
    assert_eq!(c.device_need(), 0);
}
