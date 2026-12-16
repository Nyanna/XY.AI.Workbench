use crate::b::compute_path::ComputePath;
use crate::d::kernel_enum::Kernel;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::scorer_path::scorer_path;
use std::option::Option::None;

#[test]
fn scorer_without_adoption_is_not_loaded_even_if_its_kernel_is_resident() {
    let r = gpu_rig();
    r.core.kernel(&scorer_path()).unwrap();
    assert!(! r.core.is_loaded(ResourceKind::Scorer, None));
    assert!(r.regs.entries(QueueKind::Gpu).is_empty());
}
