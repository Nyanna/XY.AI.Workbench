use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::i::phase_vram::PhaseVram;
use crate::h::reserved_vram::ReservedVram;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use std::ops::Deref;

impl VramManager {
    /// Sum of the live extent sizes.
    pub(crate) fn weights_used(&self) -> u64 {
        match &*lock(&self.phase) {
            PhaseVram::Ready(r) => r.bookkeeping.live_bytes(ArenaKind::Weights),
            _ => 0,
        }
    }
}
