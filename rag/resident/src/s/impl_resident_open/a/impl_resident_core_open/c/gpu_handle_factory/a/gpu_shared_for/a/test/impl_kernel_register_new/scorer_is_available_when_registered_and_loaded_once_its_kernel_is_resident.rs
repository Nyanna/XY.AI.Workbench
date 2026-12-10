use crate::b::compute_path::ComputePath;
use crate::d::kernel::Kernel;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::scorer_path::scorer_path;
use std::option::Option::None;

#[test]
fn scorer_is_available_when_registered_and_loaded_once_its_kernel_is_resident() {
    let r = gpu_rig();
    r.core.adopt_scorer();
    r.core.activate().unwrap();
    assert_eq!(r.regs.entries_of(QueueKind::Gpu, ResourceKind::Scorer).len(), 1);
    assert!(! r.core.is_loaded(ResourceKind::Scorer, None));
    r.core.kernel(&scorer_path()).unwrap();
    assert!(r.core.is_loaded(ResourceKind::Scorer, None));
}
