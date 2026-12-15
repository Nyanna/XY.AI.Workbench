use crate::b::batch_compute::BatchCompute;
use crate::a::compute_error::ComputeError;
use crate::a::device_kind::DeviceKind;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use crate::g::create_default::create_default::create_default;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn default_matches_gpu_availability() {
    match GpuBatchCompute::new() {
        Ok(_) => assert_eq!(create_default().kind(), DeviceKind::GpuKind),
        Err(e) => {
            assert!(matches!(e, ComputeError::GpuUnavailable(_)));
            assert_eq!(create_default().kind(), DeviceKind::CpuKind);
        }
    }
}
