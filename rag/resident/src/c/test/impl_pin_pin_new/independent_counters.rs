use crate::a::pin_count::PinCount;
use crate::b::pin_pin::PinPin;

#[test]
fn independent_counters() {
    let a = PinCount::new();
    let b = PinCount::new();
    let _p = PinPin::new((), &a);
    assert_eq!(a.count(), 1);
    assert_eq!(b.count(), 0);
}
