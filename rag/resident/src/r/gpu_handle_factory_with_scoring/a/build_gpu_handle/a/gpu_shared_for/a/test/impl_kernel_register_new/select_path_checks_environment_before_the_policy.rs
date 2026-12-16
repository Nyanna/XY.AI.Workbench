use crate::b::compute_path::ComputePath;
use crate::e::resource_requirements::ResourceRequirements;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_policy::TestPolicy;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::scorer_path::scorer_path;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::a::execution_environment::ExecutionEnvironment::GpuOnly;
use crate::a::resource_kind::ResourceKind::Index;
use crate::a::resource_kind::ResourceKind::Scorer;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn select_path_checks_environment_before_the_policy() {
    let r = cpu_rig();
    let gpu_only = ResourceRequirements::new(
        Scorer,
        GpuOnly,
    );
    assert_eq!(
        r.core.select_path(& gpu_only), Err(SubengineError::NoPath { kind :
        Scorer })
    );
    assert_eq!(r.policy.calls.load(Ordering::SeqCst), 0);
    let cpu = ResourceRequirements::new(
        Scorer,
        CpuOnly,
    );
    assert_eq!(r.core.select_path(& cpu), Ok(scorer_path()));
    assert_eq!(r.policy.calls.load(Ordering::SeqCst), 1);
    let index = ResourceRequirements::new(
        Index,
        Any,
    );
    let err = r.core.select_path(&index).unwrap_err();
    assert_eq!(err, SubengineError::NoPath { kind : Index });
    assert_eq!(err.to_string(), "kein Compute-Pfad für Index");
    assert_eq!(r.policy.calls.load(Ordering::SeqCst), 2);
}
