use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
use crate::a::transfer_report::TransferReport;
use crate::b::normalize_device_transfer::normalizeDeviceTransfer;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;

impl DeviceTransfer {
    /// Runs on the current thread; must not be called from async threads.
    pub(crate) fn load_segment_blocking(
        &self,
        entries: &[EntryId],
    ) -> Result<TransferReport, DeviceTransferError> {
        let entries = normalizeDeviceTransfer(entries);
        if entries.is_empty() {
            return Ok(TransferReport::default());
        }
        match self.try_direct(&entries)? {
            Some(report) => Ok(report),
            None => self.gather(&entries),
        }
    }
}
