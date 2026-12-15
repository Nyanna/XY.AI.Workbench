use crate::a::adapter_error::AdapterError;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::d_type::DTypeD;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::host_source::HostSource;
use crate::b::layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::backend_gpu::backendGpu;
use std::iter::Iterator;
use std::mem::drop;
use std::option::Option::Some;
use std::result::Result::Err;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::b::host_source::HostSource::Pageable;

#[test]
fn wrap_tensor_views_device_memory() {
    let Some(b) = backendGpu() else { return };
    let region = b.allocate(Weights, 16, 4).unwrap();
    let values = [1.0f32, 2.0, 3.0, 4.0];
    let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    b.upload(&region, Pageable(&bytes)).unwrap().wait().unwrap();
    let layout = LayoutLayout::contiguous(&[4], DTypeD::F32);
    let tensor = unsafe { b.wrap_tensor(&region, &layout) }.unwrap();
    assert_eq!(tensor.dims(), & [4]);
    assert_eq!(tensor.to_host_bytes().unwrap(), bytes);
    drop(tensor);
    b.free(&region).unwrap();
    assert!(
        matches!(unsafe { b.wrap_tensor(& region, & layout) },
        Err(BackendErrorMemory::StaleRegion))
    );
}
