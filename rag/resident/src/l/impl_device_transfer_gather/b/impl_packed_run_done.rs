use crate::a::entry_id::EntryId;
use crate::l::impl_device_transfer_gather::a::packed_run::PackedRun;

impl PackedRun {
    pub(crate) fn done(&self) -> usize {
        self.entries.len() + self.removed
    }
}
