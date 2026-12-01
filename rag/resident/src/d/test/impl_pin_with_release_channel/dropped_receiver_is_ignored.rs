use crate::b::pin::Pin;
use crate::a::pin_count::PinCount;
use std::mem::drop;
use std::sync::mpsc::channel;

#[test]
fn dropped_receiver_is_ignored() {
    let c = PinCount::new();
    let (tx, rx) = channel();
    drop(rx);
    let p = Pin::with_release_channel(1u8, &c, tx);
    drop(p);
    assert_eq!(c.count(), 0);
}
