use crate::e::load_manager::LoadManager;
use crate::b::lru_map::LruMap;
use crate::c::state_load_strategy::StateLoadStrategy;
use log::debug;

impl LoadManager {
    pub(crate) fn mark_segment_loaded(&self, segment: u64, bytes: u64) {
        self.lock().segments.insert(segment, (), bytes);
        log::debug!("segment loaded: segment={} bytes={}", segment, bytes);
    }
}
