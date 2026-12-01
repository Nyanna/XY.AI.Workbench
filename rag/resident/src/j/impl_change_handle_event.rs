use crate::i::change_handle::ChangeHandle;
use crate::h::entry_kernel::EntryKernel;
use crate::d::event::Event;

impl ChangeHandle {
    pub(crate) fn event(&self) -> &Event {
        &self.entry.event
    }
}
