use crate::b::change_status::ChangeStatus;
use crate::h::entry_kernel::EntryKernel;
use crate::b::event_signal::EventSignal;
use std::ops::DerefMut;

impl EntryKernel {
    pub(crate) fn finish(&self, status: ChangeStatus) {
        *self.status.lock() = status;
        self.signal.signal();
    }
}
