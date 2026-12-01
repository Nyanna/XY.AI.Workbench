use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::model_rig::ModelRig;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::test_dir_subengine::TestDirSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::descriptor_subengine::descriptorSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::device_fixture::deviceFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::model_cfg::model_cfg;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::registry_subengine_test::registrySubengineTest;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::shared_with::shared_with;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::write_model_subengine::write_modelSubengine;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) fn model_rig() -> ModelRig {
    let dir = TestDirSubengine::new();
    write_modelSubengine(&dir);
    let calls = Arc::new(AtomicUsize::new(0));
    let backend = MockBackendFixture::single();
    let sub = GpuSubengine::new(
        deviceFixture(0),
        Arc::clone(&backend) as Arc<dyn GpuBackendBackend>,
        shared_with(registrySubengineTest(&calls, descriptorSubengine(&dir, "bert"))),
        model_cfg(),
        )
        .unwrap();
    let desc = descriptorSubengine(&dir, "custom");
    ModelRig {
        _dir: dir,
        sub,
        desc,
        calls,
    }
}
