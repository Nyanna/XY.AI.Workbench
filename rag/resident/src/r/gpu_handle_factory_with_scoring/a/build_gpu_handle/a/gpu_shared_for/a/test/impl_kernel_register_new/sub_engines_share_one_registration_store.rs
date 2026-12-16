use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_with::rig_with;
use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::queue_kind::QueueKind::Shared;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn sub_engines_share_one_registration_store() {
    let regs = Arc::new(QueueRegistrations::new());
    let a = rig_with(configSubengine("cpu0", Cpu), regs.clone());
    let b = rig_with(configSubengine("gpu0", Gpu(0)), regs.clone());
    for r in [&b, &a] {
        r.core.adopt_scorer();
        r.core.activate().unwrap();
    }
    let shared = regs.entries(Shared);
    let names: Vec<&str> = shared.iter().map(|r| r.subengine.as_str()).collect();
    assert_eq!(names, vec!["gpu0", "cpu0"]);
    assert_eq!(regs.entries(QueueKind::Gpu).len(), 1);
    assert_eq!(regs.entries(QueueKind::Cpu).len(), 1);
    assert_eq!(regs.entries(QueueKind::Gpu) [0].device, Gpu(0));
}
