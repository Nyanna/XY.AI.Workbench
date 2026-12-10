use crate::b::compute_path::ComputePath;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_policy::TestPolicy;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::scorer_path::scorer_path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn select_path_checks_environment_before_the_policy() {
    let r = cpu_rig();
    let gpu_only = ResourceRequirements::new(
        ResourceKind::Scorer,
        ExecutionEnvironment::GpuOnly,
    );
    assert_eq!(
        r.core.select_path(& gpu_only), Err(SubengineError::NoPath { kind :
        ResourceKind::Scorer })
    );
    assert_eq!(r.policy.calls.load(Ordering::SeqCst), 0);
    let cpu = ResourceRequirements::new(
        ResourceKind::Scorer,
        ExecutionEnvironment::CpuOnly,
    );
    assert_eq!(r.core.select_path(& cpu), Ok(scorer_path()));
    assert_eq!(r.policy.calls.load(Ordering::SeqCst), 1);
    let index = ResourceRequirements::new(
        ResourceKind::Index,
        ExecutionEnvironment::Any,
    );
    let err = r.core.select_path(&index).unwrap_err();
    assert_eq!(err, SubengineError::NoPath { kind : ResourceKind::Index });
    assert_eq!(err.to_string(), "kein Compute-Pfad für Index");
    assert_eq!(r.policy.calls.load(Ordering::SeqCst), 2);
}
