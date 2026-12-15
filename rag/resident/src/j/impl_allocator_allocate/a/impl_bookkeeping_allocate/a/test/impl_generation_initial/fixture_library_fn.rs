use crate::a::device_block::DeviceBlock;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library::FixtureLibrary;
use candle_core::CudaDevice;
use cudarc::driver::DevicePtr;
use std::clone::Clone;
use std::option::Option::Some;
use std::option::Option;
use std::panic::catch_unwind;

pub(crate) fn fixtureLibrary(bytes: &[u8]) -> Option<FixtureLibrary> {
        let device = catch_unwind(|| CudaDevice::new_with_stream(0))
            .ok()?
            .ok()?;
        let stream = device.cuda_stream();
        let buf = stream.clone_htod(bytes).ok()?;
        let base_addr = {
            let (ptr, _sync) = buf.device_ptr(&stream);
            ptr
        };
        let block = DeviceBlock {
            device: device.clone(),
            base_addr,
            len_bytes: bytes.len() as u64,
        };
        Some(FixtureLibrary {
            device,
            stream,
            buf,
            block,
        })
    }
