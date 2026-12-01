use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::a::mem_info::MemInfo;
#[cfg(test)]
use crate::c::impl_budget_from_query::tests::mock_arenas::MockArenas;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn budget_from_query() {
    let ok = MockArenas(Ok(MemInfo { free: 5, total: 9 }));
    let b = Budget::from_query(&ok, 2).unwrap();
    assert_eq!(b, Budget { free : 5, total : 9, generation_reserve : 2 });
    let bad = MockArenas(Err("driver lost".to_string()));
    assert_eq!(
        Budget::from_query(& bad, 0), Err(BudgetError::MemoryQueryFailed { reason :
        "driver lost".to_string() })
    );
}
