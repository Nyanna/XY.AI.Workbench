use crate::a::compute_capability::ComputeCapability;
use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::b::gpu_probe::GpuProbe;
use crate::a::mem_info::MemInfo;
use crate::b::memory_query::MemoryQuery;
use crate::a::priority::Priority;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real::real;
use std::option::Option::Some;

#[test]
fn the_primary_context_is_retained_idempotently() {
    let backend = real();
    let info = backend.devices().unwrap().remove(0);
    assert!(backend.probe(0).compute_capability().is_none());
    assert!(backend.create_stream(0, Priority::Normal).is_err());
    assert!(backend.memory_query(0).query().is_err());
    backend.retain_primary_context(0).unwrap();
    backend.retain_primary_context(0).unwrap();
    let probe = backend.probe(0);
    assert_eq!(probe.compute_capability(), Some(info.compute_capability));
    assert_eq!(probe.device_name(), Some(info.name));
    assert!(backend.retain_primary_context(99).is_err());
}
