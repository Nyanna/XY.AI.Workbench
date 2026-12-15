use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::j::vram_manager::VramManager;
use crate::a::arena_kind::ArenaKind::Weights;

impl VramManager {
    pub(crate) fn weights_capacity(&self) -> u64 {
        self.capacities.get(Weights)
    }
}
