use crate::e::load_manager::LoadManager;
use crate::b::lru_map::LruMap;
use crate::c::state_load_strategy::StateLoadStrategy;

impl LoadManager {
    pub(crate) fn touch_segment(&self, segment: u64) {
        self.lock().segments.touch(&segment);
    }
}

#[cfg(test)]
#[path = "test/impl_load_manager_touch_segment.rs"]
mod tests;
