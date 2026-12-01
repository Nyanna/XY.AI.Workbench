use crate::b::load_meter::LoadMeter;
use crate::a::state_load::StateLoad;
use std::sync::MutexGuard;
use std::sync::PoisonError;

impl LoadMeter {
    pub(crate) fn lock(&self) -> MutexGuard<'_, StateLoad> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
