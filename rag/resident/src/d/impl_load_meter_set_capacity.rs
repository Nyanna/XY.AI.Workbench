use crate::b::load_meter::LoadMeter;
use crate::a::state_load::StateLoad;

impl LoadMeter {
    pub(crate) fn set_capacity(&self, capacity: usize) {
        self.lock().capacity = capacity;
    }
}
