use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::i::phase_vram::PhaseVram;
use crate::h::reserved_vram::ReservedVram;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use std::ops::Deref;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::i::phase_vram::PhaseVram::Ready;

impl VramManager {
    /// Sum of the live extent sizes.
    pub(crate) fn weights_used(&self) -> u64 {
        match &*lock(&self.phase) {
            Ready(r) => r.bookkeeping.live_bytes(Weights),
            _ => 0,
        }
    }
}
