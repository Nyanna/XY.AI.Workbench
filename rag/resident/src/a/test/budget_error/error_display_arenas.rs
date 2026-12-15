use crate::a::budget_error::BudgetError;
use std::convert::Into;
use std::string::ToString;
use crate::a::budget_error::BudgetError::DoesNotFit;
use crate::a::budget_error::BudgetError::MemoryQueryFailed;
use std::error::Error;

#[test]
fn error_displayArenas() {
    let e = MemoryQueryFailed {
        reason: "x".into(),
    };
    assert!(e.to_string().contains('x'));
    let e = DoesNotFit {
        requested: 7,
        usable: 3,
    };
    let s = e.to_string();
    assert!(s.contains('7') && s.contains('3'));
    let _: &dyn Error = &e;
}
