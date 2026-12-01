use crate::b::load_meter::LoadMeter;
use crate::a::state_load::StateLoad;

impl LoadMeter {
    pub(crate) fn capacity(&self) -> usize {
        self.lock().capacity
    }
}
