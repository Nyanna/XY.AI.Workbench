use crate::a::budget::Budget;
use crate::a::load_policy::LoadPolicy;
use crate::a::mib_arenas::MIBArenas;
use std::default::Default;

#[test]
fn with_budget_uses_usable() {
    let budget = Budget {
        free: 900 * MIBArenas,
        total: 2000 * MIBArenas,
        generation_reserve: 100 * MIBArenas,
    };
    let p = LoadPolicy::default().with_budget(&budget);
    assert_eq!(p.segment_bytes(), 100 * MIBArenas);
    let tiny = Budget {
        free: 10,
        total: 100,
        generation_reserve: 50,
    };
    assert_eq!(LoadPolicy::default().with_budget(& tiny).segment_bytes(), 4 * MIBArenas);
}
