use crate::i::change_handle::ChangeHandle;
use crate::h::entry_kernel::EntryKernel;

impl ChangeHandle {
    pub(crate) fn cancel(&self) -> bool {
        self.entry.try_cancel()
    }
}
