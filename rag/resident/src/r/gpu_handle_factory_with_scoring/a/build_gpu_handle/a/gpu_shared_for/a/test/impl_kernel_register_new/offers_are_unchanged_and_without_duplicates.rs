use crate::a::resource_kind::ResourceKind;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine_fn::rigSubengine;
use crate::a::device_handle::DeviceHandle::Cpu;

#[test]
fn offers_are_unchanged_and_without_duplicates() {
    let mut cfg = configSubengine("cpu0", Cpu);
    cfg.offers = vec![ResourceKind::Scorer, ResourceKind::Encoder, ResourceKind::Scorer];
    let r = rigSubengine(cfg);
    assert_eq!(r.core.offers(), vec![ResourceKind::Scorer, ResourceKind::Encoder]);
    r.core.activate().unwrap();
    assert_eq!(r.core.offers(), vec![ResourceKind::Scorer, ResourceKind::Encoder]);
}
