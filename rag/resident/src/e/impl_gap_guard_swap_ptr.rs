use crate::d::gap_guard::GapGuard;
use crate::b::mutation_error::MutationError;
use crate::b::ptr_cell::PtrCell;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use crate::b::mutation_error::MutationError::Misaligned;
use crate::b::mutation_error::MutationError::NullPointer;
use std::sync::atomic::Ordering::Release;

impl<'g> GapGuard<'g> {
    /// Copy-on-write publish: atomically swaps the pointer to `new` (Release) and
    /// returns the previous value. The caller frees the old structure only after
    /// the subengine no longer reads it.
    pub(crate) fn swap_ptr(&self, cell: &PtrCell, new: u64) -> Result<u64, MutationError> {
        if new == 0 {
            return Err(NullPointer);
        }
        if new % 8 != 0 {
            return Err(Misaligned {
                value: new,
            });
        }
        Ok(cell.atomic().swap(new, Release))
    }
}
