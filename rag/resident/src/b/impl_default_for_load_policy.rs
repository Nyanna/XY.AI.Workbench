use crate::a::load_policy::LoadPolicy;
use crate::a::mib_arenas::MIBArenas;
use std::default::Default;

impl Default for LoadPolicy {
    fn default() -> Self {
        Self {
            density_threshold: DEFAULT_DENSITY,
            segment_bytes: DEFAULT_SEGMENT_BYTES,
            direct_map_max_bytes: DEFAULT_DIRECT_MAP_MAX_BYTES,
        }
    }
}

const DEFAULT_DENSITY: f64 = 0.12;

const DEFAULT_DIRECT_MAP_MAX_BYTES: u64 = 64 * 1024;

const DEFAULT_SEGMENT_BYTES: u64 = 64 * MIBArenas;
