use crate::b::pin::Pin;
use crate::a::pin_count::PinCount;
use std::mem::forget;

#[test]
fn forget_keeps_count_raised() {
    let c = PinCount::new();
    forget(Pin::new(1, &c));
    assert_eq!(c.count(), 1);
}
