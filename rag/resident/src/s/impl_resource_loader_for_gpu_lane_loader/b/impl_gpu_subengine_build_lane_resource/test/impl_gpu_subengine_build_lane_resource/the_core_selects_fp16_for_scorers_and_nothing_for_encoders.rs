use crate::b::compute_path::ComputePath;
use crate::a::d_type::DTypeD;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::scorer_req::scorer_req;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_fn::subengine;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn the_core_selects_fp16_for_scorers_and_nothing_for_encoders() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    let path = sub.core().select_path(&scorer_req()).unwrap();
    assert_eq!(path.dtype, DTypeD::F16);
    assert_eq!(path.kernel, "score_dot");
    assert_eq!(path.lane, LaneKind::Query);
    let encoder = ResourceRequirements::new(
        Encoder,
        Any,
    );
    assert_eq!(
        sub.core().select_path(& encoder).unwrap_err(), SubengineError::NoPath { kind :
        ResourceKind::Encoder }
    );
    let cpu_only = ResourceRequirements::new(
        Scorer,
        CpuOnly,
    );
    assert!(sub.core().select_path(& cpu_only).is_err());
}
