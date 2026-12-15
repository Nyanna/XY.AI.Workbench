use crate::f::gpu_error::GpuError;
use crate::i::phase_vram::PhaseVram;
use crate::k::reserve_guard::ReserveGuard;
use crate::h::reserved_vram::ReservedVram;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use std::clone::Clone;
use std::mem::drop;
use std::ops::Deref;
use std::ops::DerefMut;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::PoisonError;
use crate::i::phase_vram::PhaseVram::Idle;
use crate::i::phase_vram::PhaseVram::Ready;
use crate::i::phase_vram::PhaseVram::Reserving;

impl VramManager {
    pub(crate) fn reserved(&self) -> Result<Arc<ReservedVram>, GpuError> {
        let mut phase = lock(&self.phase);
        loop {
            match &*phase {
                Ready(r) => return Ok(Arc::clone(r)),
                Reserving => {
                    phase = self
                        .changed
                        .wait(phase)
                        .unwrap_or_else(PoisonError::into_inner);
                }
                Idle => break,
            }
        }
        *phase = Reserving;
        drop(phase);
        let mut guard = ReserveGuard {
            owner: self,
            armed: true,
        };
        let reserved = Arc::new(self.reserve_all()?);
        *lock(&self.phase) = Ready(Arc::clone(&reserved));
        guard.armed = false;
        self.changed.notify_all();
        Ok(reserved)
    }
}
