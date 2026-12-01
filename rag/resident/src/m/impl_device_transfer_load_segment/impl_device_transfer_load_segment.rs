use crate::a::blocking_error::BlockingError;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
use crate::a::transfer_report::TransferReport;
use crate::b::read_blocking::read_blocking;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;

impl DeviceTransfer {
    /// Whole segment: direct copy if possible, otherwise the gather path. Runs in the blocking pool.
    pub(crate) async fn load_segment(
        self: &Arc<Self>,
        entries: Vec<EntryId>,
    ) -> Result<TransferReport, DeviceTransferError> {
        let this = Arc::clone(self);
        match read_blocking(move || this.load_segment_blocking(&entries)).await {
            Ok(result) => result,
            Err(e) => Err(self.blocking_failure(e)),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_device_transfer_load_segment.rs"]
mod tests;
