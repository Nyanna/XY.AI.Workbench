use crate::a::tier_budget::TierBudget;
use std::default::Default;

#[test]
fn budget_usable_saturates() {
    assert_eq!(TierBudget::new(100, 30, 20).usable(), 50);
    assert_eq!(TierBudget::new(10, 30, 20).usable(), 0);
    assert_eq!(TierBudget::new(100, 100, u64::MAX).usable(), 0);
    assert_eq!(TierBudget::new(100, 0, 0).usable(), 100);
    assert_eq!(TierBudget::default().usable(), 0);
}
