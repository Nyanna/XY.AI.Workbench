use crate::a::entry_id::EntryId;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::d::residency_directory::ResidencyDirectory;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::a::lock::lock;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::TryLockError;
use std::sync::TryLockError::Poisoned;
use std::sync::TryLockError::WouldBlock;

impl InnerState {
    /// Called after a successful index write through the wrapper. The residency mutex may be
    /// held by the caller of the wrapper, so it is never waited for: a busy mutex defers the
    /// decision to `SlotUpdates::apply`, which receives the directory.
    pub(crate) fn note_write(&self, id: EntryId, stamp: Stamp) {
        match self.services.residency().try_lock() {
            Ok(directory) => self.consider_mirror(&directory, id, stamp),
            Err(Poisoned(poisoned)) => {
                self.consider_mirror(&poisoned.into_inner(), id, stamp);
            }
            Err(WouldBlock) => {
                if self.find_valid_slot(id).is_some() {
                    lock(&self.mirror_candidates).push((id, stamp));
                }
            }
        }
    }
}
