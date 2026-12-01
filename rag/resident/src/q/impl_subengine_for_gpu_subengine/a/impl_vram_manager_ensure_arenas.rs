use crate::f::gpu_error::GpuError;
use crate::h::reserved_vram::ReservedVram;
use crate::j::vram_manager::VramManager;
use std::result::Result;

impl VramManager {
    /// Idempotent. Reserves all six arenas once. A failure is not cached.
    pub(crate) fn ensure_arenas(&self) -> Result<(), GpuError> {
        self.reserved().map(|_| ())
    }
}
