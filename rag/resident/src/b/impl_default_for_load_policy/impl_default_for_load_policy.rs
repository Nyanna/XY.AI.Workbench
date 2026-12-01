use crate::b::impl_default_for_load_policy::a::default_density::DEFAULT_DENSITY;
use crate::b::impl_default_for_load_policy::a::default_direct_map_max_bytes::DEFAULT_DIRECT_MAP_MAX_BYTES;
use crate::b::impl_default_for_load_policy::a::default_segment_bytes::DEFAULT_SEGMENT_BYTES;
use crate::a::load_policy::LoadPolicy;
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
