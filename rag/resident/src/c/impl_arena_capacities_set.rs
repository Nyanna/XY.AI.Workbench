use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;

impl ArenaCapacities {
    pub(crate) fn set(&mut self, k: ArenaKind, bytes: u64) {
        self.bytes[k.slot()] = bytes;
    }
}
