use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use std::ops::Index;
use std::result::Result::Ok;
use crate::a::queue_kind::QueueKind::Cpu;

#[test]
fn registered_lanes_are_the_cores_lanes() {
    let r = cpu_rig();
    r.core.adopt_scorer();
    r.core.activate().unwrap();
    let reg = r.regs.entries(Cpu).remove(0);
    reg.lanes[0].1.lock().unwrap().params_mut()[0] = 9;
    assert_eq!(r.core.with_lane(LaneKind::Query, | l | l.params() [0]), Ok(9));
}
