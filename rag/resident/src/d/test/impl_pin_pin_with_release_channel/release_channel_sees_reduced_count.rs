use crate::a::pin_count::PinCount;
use crate::b::pin_pin::PinPin;
use std::mem::drop;
use std::sync::mpsc::channel;

#[test]
fn release_channel_sees_reduced_count() {
    let c = PinCount::new();
    let (tx, rx) = channel();
    let p = PinPin::with_release_channel(5u32, &c, tx);
    drop(p);
    assert_eq!(rx.recv().unwrap(), 5);
    assert_eq!(c.count(), 0);
    assert!(rx.try_recv().is_err());
}
