use std::thread::spawn;
use crate::b::gate_guard::GateGuard;
use crate::a::gate_measurement::GateMeasurement;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn gate_is_released_by_a_panicking_holder() {
    let gate = Arc::new(GateMeasurement::new());
    let other = Arc::clone(&gate);
    let result = spawn(move || {
            let _turn = other.enter();
            panic!("holder failed");
        })
        .join();
    assert!(result.is_err());
    let _turn = gate.enter();
}
