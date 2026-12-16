use crate::a::arena_budget::ArenaBudget;
use std::fmt;

impl fmt::Display for ArenaBudget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "capacity={} reserve={} live={} deferred={} headroom={} available={} utilization={:.1}%",
            self.capacity, self.reserve, self.live, self.deferred, self.headroom, self
            .available, self.utilization() * 100.0
        )
    }
}
