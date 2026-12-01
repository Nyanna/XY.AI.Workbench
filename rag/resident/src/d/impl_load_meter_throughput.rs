use crate::b::load_meter::LoadMeter;
use crate::a::state_load::StateLoad;

impl LoadMeter {
    pub(crate) fn throughput(&self) -> f64 {
        self.lock().throughput
    }
}
