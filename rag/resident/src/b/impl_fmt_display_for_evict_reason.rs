use crate::a::evict_reason::EvictReason;
use std::fmt;

impl fmt::Display for EvictReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            match self {
                EvictReason::Idle => "idle",
                EvictReason::Pressure => "pressure",
                EvictReason::SpaceNeed => "space-need",
            },
        )
    }
}
