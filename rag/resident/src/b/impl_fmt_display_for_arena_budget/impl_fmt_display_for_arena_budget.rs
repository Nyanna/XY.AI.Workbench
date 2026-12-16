use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::arena_budget::ArenaBudget;
use std::fmt;

impl Display for ArenaBudget {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(
            f,
            "capacity={} reserve={} live={} deferred={} headroom={} available={} utilization={:.1}%",
            self.capacity, self.reserve, self.live, self.deferred, self.headroom, self
            .available, self.utilization() * 100.0
        )
    }
}
