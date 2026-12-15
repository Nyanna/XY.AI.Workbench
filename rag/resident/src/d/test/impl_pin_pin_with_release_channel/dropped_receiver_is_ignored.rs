use crate::a::pin_count::PinCount;
use crate::b::pin_pin::PinPin;
use std::mem::drop;
use std::sync::mpsc::channel;

#[test]
fn dropped_receiver_is_ignored() {
    let c = PinCount::new();
    let (tx, rx) = channel();
    drop(rx);
    let p = PinPin::with_release_channel(1u8, &c, tx);
    drop(p);
    assert_eq!(c.count(), 0);
}
