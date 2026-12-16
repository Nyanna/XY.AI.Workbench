use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::model_rig::ModelRig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_dir_subengine::TestDirSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::descriptor_subengine::descriptorSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::device_fixture::deviceFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::model_cfg::model_cfg;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::registry_subengine_test::registrySubengineTest;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::shared_with::shared_with;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_model_subengine::write_modelSubengine;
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
