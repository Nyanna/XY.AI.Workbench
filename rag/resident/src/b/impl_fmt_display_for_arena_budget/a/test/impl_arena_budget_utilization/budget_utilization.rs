use crate::a::arena_budget::ArenaBudget;

#[test]
fn budget_utilization() {
    let b = ArenaBudget {
        capacity: 0,
        reserve: 0,
        live: 0,
        deferred: 0,
        headroom: 0,
        available: 0,
    };
    assert_eq!(b.utilization(), 0.0);
    let b = ArenaBudget {
        capacity: 1000,
        reserve: 0,
        live: 250,
        deferred: 250,
        headroom: 0,
        available: 500,
    };
    assert_eq!(b.utilization(), 0.5);
}
