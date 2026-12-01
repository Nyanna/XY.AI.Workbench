use crate::a::budget_error::BudgetError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_displayArenas() {
    let e = BudgetError::MemoryQueryFailed {
        reason: "x".into(),
    };
    assert!(e.to_string().contains('x'));
    let e = BudgetError::DoesNotFit {
        requested: 7,
        usable: 3,
    };
    let s = e.to_string();
    assert!(s.contains('7') && s.contains('3'));
    let _: &dyn std::error::Error = &e;
}
