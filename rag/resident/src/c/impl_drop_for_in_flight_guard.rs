use crate::b::in_flight_guard::InFlightGuard;
use crate::a::lock::lock;
use std::ops::Drop;

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        lock(&self.set).remove(&self.key);
    }
}
