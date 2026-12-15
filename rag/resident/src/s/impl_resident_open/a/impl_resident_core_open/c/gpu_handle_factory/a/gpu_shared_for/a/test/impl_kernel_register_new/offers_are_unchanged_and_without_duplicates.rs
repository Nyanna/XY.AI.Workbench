use crate::a::device_handle::DeviceHandle;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine_fn::rigSubengine;
use crate::a::device_handle::DeviceHandle::CpuHandle;

#[test]
fn offers_are_unchanged_and_without_duplicates() {
    let mut cfg = configSubengine("cpu0", CpuHandle);
    cfg.offers = vec![ResourceKind::Scorer, ResourceKind::Encoder, ResourceKind::Scorer];
    let r = rigSubengine(cfg);
    assert_eq!(r.core.offers(), vec![ResourceKind::Scorer, ResourceKind::Encoder]);
    r.core.activate().unwrap();
    assert_eq!(r.core.offers(), vec![ResourceKind::Scorer, ResourceKind::Encoder]);
}
