use crate::a::min_alignment::MIN_ALIGNMENT;
use crate::a::segment_arena_config::SegmentArenaConfig;
use std::default::Default;

impl Default for SegmentArenaConfig {
    fn default() -> Self {
        SegmentArenaConfig {
            alignment: MIN_ALIGNMENT,
            reserve_bp: 0,
            concurrent_replacements: 1,
        }
    }
}
