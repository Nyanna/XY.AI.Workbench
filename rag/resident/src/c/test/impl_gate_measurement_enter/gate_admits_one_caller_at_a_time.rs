use crate::b::gate_guard::GateGuard;
use crate::a::gate_measurement::GateMeasurement;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::spawn;
use std::thread::yield_now;

#[test]
fn gate_admits_one_caller_at_a_time() {
    let gate = Arc::new(GateMeasurement::new());
    let inside = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..6)
        .map(|_| {
            let gate = Arc::clone(&gate);
            let inside = Arc::clone(&inside);
            spawn(move || {
                for _ in 0..5 {
                    let _turn = gate.enter();
                    assert_eq!(inside.fetch_add(1, Ordering::SeqCst), 0);
                    yield_now();
                    inside.fetch_sub(1, SeqCst);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
}
