use crate::a::blocking_error::BlockingError;
use crate::a::device_handle::DeviceHandle;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::b::event_error::EventError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::f::h2d::h2d;
use crate::a::blocking_error::BlockingError::Cancelled;
use crate::a::blocking_error::BlockingError::Panicked;
use std::string::ToString;

impl DeviceTransfer {
    pub(crate) fn blocking_failure(&self, error: BlockingError) -> DeviceTransferError {
        let cause = match error {
            Cancelled => "cancelled",
            Panicked => "panicked",
        };
        h2d(EventError {
            device: self.backend.device(),
            cause: cause.to_string(),
        })
    }
}
