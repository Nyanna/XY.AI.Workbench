use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use crate::a::queue_kind::QueueKind::Cpu;
use std::mem::drop;
use std::ops::Index;

#[test]
fn registrations_outlive_the_core() {
    let r = cpu_rig();
    r.core.adopt_scorer();
    r.core.activate().unwrap();
    let RigSubengine { core, regs, .. } = r;
    let reg = regs.entries(Cpu).remove(0);
    drop(core);
    assert_eq!(reg.lanes.len(), 2);
    assert_eq!(reg.lanes[0].1.lock().unwrap().kind(), LaneKind::Query);
    assert_eq!(regs.entries(Cpu).len(), 1);
}
