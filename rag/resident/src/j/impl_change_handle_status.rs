use crate::i::change_handle::ChangeHandle;
use crate::b::change_status::ChangeStatus;
use crate::h::entry_kernel::EntryKernel;
use std::clone::Clone;

impl ChangeHandle {
    pub(crate) fn status(&self) -> ChangeStatus {
        self.entry.status.lock().clone()
    }
}
