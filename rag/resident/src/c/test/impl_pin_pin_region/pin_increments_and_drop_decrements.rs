use crate::a::pin_count::PinCount;
use crate::b::pin_pin::PinPin;
use std::clone::Clone;
use std::mem::drop;

#[test]
fn pin_increments_and_drop_decrements() {
    let c = PinCount::new();
    let clone = c.clone();
    let p = PinPin::new(7u32, &c);
    assert_eq!(* p.region(), 7);
    assert_eq!(clone.count(), 1);
    assert!(! clone.is_unpinned());
    let q: PinPin<u32> = PinPin::new(8, &clone);
    assert_eq!(c.count(), 2);
    drop(p);
    drop(q);
    assert!(c.is_unpinned());
}
