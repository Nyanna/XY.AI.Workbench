use crate::c::access_region::AccessRegion;
use crate::a::arena_kind::ArenaKind;
use crate::i::phase_vram::PhaseVram;
use crate::h::reserved_vram::ReservedVram;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option;
use crate::i::phase_vram::PhaseVram::Ready;

impl VramManager {
    /// Region of a reserved arena (clone); `None` before `ensure_arenas`.
    pub(crate) fn arena_region(&self, kind: ArenaKind) -> Option<AccessRegion> {
        match &*lock(&self.phase) {
            Ready(r) => r.regions.get(&kind).cloned(),
            _ => None,
        }
    }
}
