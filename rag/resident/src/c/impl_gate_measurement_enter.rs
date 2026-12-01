use crate::b::gate_guard::GateGuard;
use crate::a::gate_measurement::GateMeasurement;
use crate::a::lock::lock;
use std::ops::Deref;
use std::ops::DerefMut;

impl GateMeasurement {
    pub(crate) fn enter(&self) -> GateGuard<'_> {
        let mut busy = lock(&self.busy);
        while *busy {
            busy = self.freed.wait(busy).unwrap_or_else(|e| e.into_inner());
        }
        *busy = true;
        GateGuard { gate: self }
    }
}

#[cfg(test)]
#[path = "test/impl_gate_measurement_enter.rs"]
mod tests;
