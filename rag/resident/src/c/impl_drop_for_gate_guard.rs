use crate::b::gate_guard::GateGuard;
use crate::a::gate_measurement::GateMeasurement;
use crate::a::lock::lock;
use std::ops::DerefMut;
use std::ops::Drop;

impl Drop for GateGuard<'_> {
    fn drop(&mut self) {
        *lock(&self.gate.busy) = false;
        self.gate.freed.notify_one();
    }
}
