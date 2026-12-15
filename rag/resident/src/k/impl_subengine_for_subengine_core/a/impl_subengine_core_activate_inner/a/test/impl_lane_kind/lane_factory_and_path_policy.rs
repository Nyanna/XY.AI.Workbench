use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::cpu_lane_factory::CpuLaneFactory;
use crate::a::cpu_path_policy::CpuPathPolicy;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::a::lane_kind::LaneKind;
use crate::f::path_policy::PathPolicy;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::variant::Variant;
use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::lane_kind::LaneKind::Insert;
use crate::a::lane_kind::LaneKind::Query;

#[test]
fn lane_factory_and_path_policy() {
    let lane = CpuLaneFactory
        .create(&LaneConfig::preset(Insert, DeviceHandle::CpuHandle))
        .unwrap();
    assert_eq!((lane.kind(), lane.device()), (LaneKind::Insert, DeviceHandle::CpuHandle));
    assert!(lane.stream().is_none());
    let caps = precision_capabilities(DeviceKind::CpuKind);
    let select = |kind| {
        CpuPathPolicy
            .select(
                &ResourceRequirements::new(
                    kind,
                    Any,
                ),
                &caps,
                DeviceHandle::CpuHandle,
            )
    };
    let path = |kernel: &str| ComputePath {
        kernel: kernel.to_string(),
        dtype: DTypeD::F32,
        variant: Variant { dim: None, tile: None },
        lane: Query,
    };
    assert_eq!(select(ResourceKind::Scorer), Some(path("score_dot")));
    assert_eq!(select(ResourceKind::Encoder), Some(path("encoder")));
    assert_eq!(select(ResourceKind::CrossEncoder), Some(path("encoder")));
    assert_eq!(select(ResourceKind::Tokenizer), None);
    assert_eq!(select(ResourceKind::Index), None);
}
