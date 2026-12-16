use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use crate::e::reconciler::Reconciler;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::TryLockError;

impl GpuManager {
    /// Is an unseen index signal pending? Never blocks.
    pub(crate) fn signal_pending(&self) -> bool {
        match self.inner.reconciler.try_lock() {
            Ok(guard) => guard.as_ref().is_some_and(|r| r.pending()),
            Err(TryLockError::Poisoned(poisoned)) => {
                poisoned.into_inner().as_ref().is_some_and(|r| r.pending())
            }
            Err(TryLockError::WouldBlock) => true,
        }
    }
}
