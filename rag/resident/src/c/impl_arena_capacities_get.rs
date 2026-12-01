use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;

impl ArenaCapacities {
    pub(crate) fn get(&self, k: ArenaKind) -> u64 {
        self.bytes[k.slot()]
    }
}
