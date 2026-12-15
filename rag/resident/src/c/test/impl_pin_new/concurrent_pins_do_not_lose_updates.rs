use crate::b::pin::PinPin;
use crate::a::pin_count::PinCount;
use std::clone::Clone;
use std::iter::Iterator;
use std::thread;
use std::vec::Vec;
use std::thread::spawn;

#[test]
fn concurrent_pins_do_not_lose_updates() {
    let c = PinCount::new();
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let c = c.clone();
            spawn(move || {
                for j in 0..1000 {
                    let _p = PinPin::new(i * j, &c);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert!(c.is_unpinned());
}
