use candle_core::CudaDevice;
use std::clone::Clone;

#[derive(Debug, Clone)]
pub(crate) struct DeviceBlock {
    pub(crate) device: CudaDevice,
    pub(crate) base_addr: u64,
    pub(crate) len_bytes: u64,
}
