use crate::i::phase_vram::PhaseVram;
use crate::k::reserve_guard::ReserveGuard;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use std::ops::DerefMut;
use std::ops::Drop;

impl Drop for ReserveGuard<'_> {
    fn drop(&mut self) {
        if self.armed {
            *lock(&self.owner.phase) = PhaseVram::Idle;
            self.owner.changed.notify_all();
        }
    }
}
