use crate::a::evict_reason::EvictReason::Idle;
use crate::a::evict_reason::EvictReason::Pressure;
use crate::a::evict_reason::EvictReason::SpaceNeed;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::evict_reason::EvictReason;
use std::fmt;

impl Display for EvictReason {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(
            match self {
                Idle => "idle",
                Pressure => "pressure",
                SpaceNeed => "space-need",
            },
        )
    }
}
