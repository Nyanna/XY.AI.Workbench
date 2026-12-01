use crate::i::phase_vram::PhaseVram;
use crate::h::reserved_vram::ReservedVram;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use std::ops::Deref;

impl VramManager {
    pub(crate) fn arenas_ready(&self) -> bool {
        matches!(&* lock(& self.phase), PhaseVram::Ready(_))
    }
}
