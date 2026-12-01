use crate::a::replacement_budget::ReplacementBudget;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn replacement_budget_math() {
    let rb = ReplacementBudget {
        live_bytes: 10,
        replacements: 3,
        largest_segment: u64::MAX,
    };
    assert_eq!(rb.headroom(), u64::MAX);
    assert_eq!(rb.swap_need(5), Some(15));
    assert_eq!(rb.swap_need(u64::MAX), None);
}
