use crate::a::pin_count::PinCount;

#[test]
fn new_count_is_zero() {
    let c = PinCount::new();
    assert_eq!(c.count(), 0);
    assert!(c.is_unpinned());
}
