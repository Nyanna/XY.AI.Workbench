use crate::a::arena_kind::ArenaKind::Weights;
use crate::b::arena_capacities::ArenaCapacities;
use crate::j::vram_manager::VramManager;

impl VramManager {
    pub(crate) fn weights_capacity(&self) -> u64 {
        self.capacities.get(Weights)
    }
}
