use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use std::iter::Iterator;

impl ArenaCapacities {
    /// Saturating sum over the device arenas; host arenas do not count.
    pub(crate) fn device_need(&self) -> u64 {
        ArenaKind::ALL
            .iter()
            .filter(|k| k.is_device())
            .fold(0u64, |acc, k| acc.saturating_add(self.get(*k)))
    }
}

#[cfg(test)]
#[path = "test/impl_arena_capacities_device_need.rs"]
mod tests;
