use crate::a::pin_count::PinCount;
use crate::b::pin_pin::PinPin;
use std::mem::forget;

#[test]
fn forget_keeps_count_raised() {
    let c = PinCount::new();
    forget(PinPin::new(1, &c));
    assert_eq!(c.count(), 1);
}
