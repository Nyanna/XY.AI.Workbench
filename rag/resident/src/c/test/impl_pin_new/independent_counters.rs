use crate::b::pin::Pin;
use crate::a::pin_count::PinCount;

#[test]
fn independent_counters() {
    let a = PinCount::new();
    let b = PinCount::new();
    let _p = Pin::new((), &a);
    assert_eq!(a.count(), 1);
    assert_eq!(b.count(), 0);
}
