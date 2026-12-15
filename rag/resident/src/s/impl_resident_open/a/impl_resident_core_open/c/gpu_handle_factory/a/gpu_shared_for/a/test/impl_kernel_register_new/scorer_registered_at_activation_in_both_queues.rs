use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::a::index_id::IndexId;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::own_caps::own_caps;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::shared_caps::shared_caps;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Shared;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn scorer_registered_at_activation_in_both_queues() {
    let r = cpu_rig();
    r.core.adopt_scorer();
    assert!(r.regs.entries(QueueKind::Cpu).is_empty());
    r.core.activate().unwrap();
    let own = r.regs.entries_of(Cpu, Scorer);
    let shared = r.regs.entries_of(Shared, Scorer);
    assert_eq!((own.len(), shared.len()), (1, 1));
    assert_eq!(own[0].subengine, "cpu0");
    assert_eq!(own[0].device, DeviceHandle::CpuHandle);
    assert!(own[0].capabilities == own_caps());
    assert!(shared[0].capabilities == shared_caps());
    assert!(own[0].model.is_none() && own[0].index.is_none());
    let kinds: Vec<LaneKind> = own[0].lanes.iter().map(|(k, _)| *k).collect();
    assert_eq!(kinds, vec![LaneKind::Query, LaneKind::Insert]);
    assert!(r.regs.entries_of(QueueKind::Cpu, ResourceKind::Encoder).is_empty());
    assert!(r.regs.entries(QueueKind::Gpu).is_empty());
}
