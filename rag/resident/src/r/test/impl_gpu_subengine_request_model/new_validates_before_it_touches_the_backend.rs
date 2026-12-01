use crate::a::d_type::DType;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::config_fixture::configFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::device_fixture::deviceFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::shared::shared;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn new_validates_before_it_touches_the_backend() {
    let backend = MockBackendFixture::single();
    let mut cfg = configFixture();
    cfg.default_dtype = DType::BF16;
    let err = GpuSubengine::new(
        deviceFixture(0),
        Arc::clone(&backend) as Arc<dyn GpuBackendBackend>,
        shared(),
        cfg,
        )
        .err()
        .unwrap();
    assert!(matches!(err, GpuError::InvalidConfig(_)), "{err:?}");
}
