use crate::a::device_block::DeviceBlock;
use candle_core::CudaDevice;
use cudarc::driver::CudaSlice;
use cudarc::driver::CudaStream;
use std::sync::Arc;

pub(crate) struct FixtureLibrary {
        pub(crate) device: CudaDevice,
        pub(crate) stream: Arc<CudaStream>,
        pub(crate) buf: CudaSlice<u8>,
        pub(crate) block: DeviceBlock,
    }
