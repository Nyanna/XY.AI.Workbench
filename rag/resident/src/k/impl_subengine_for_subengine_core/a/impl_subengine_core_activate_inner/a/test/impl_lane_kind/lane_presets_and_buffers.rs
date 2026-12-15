use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::a::priority::Priority;
use std::iter::Iterator;
use std::option::Option::None;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::lane_kind::LaneKind::CopyD2H;
use crate::a::lane_kind::LaneKind::CopyH2D;
use crate::a::lane_kind::LaneKind::Insert;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::lane_kind::LaneKind::Update;

#[test]
fn lane_presets_and_buffers() {
    let q = LaneConfig::preset(Query, CpuHandle);
    assert_eq!(q.priority, Priority::High);
    assert_eq!(q.param_block_size, 256);
    assert_eq!(q.workspace_size, 0);
    for k in [Insert, Update, CopyH2D, CopyD2H] {
        assert_eq!(LaneConfig::preset(k, DeviceHandle::CpuHandle).priority, Priority::Normal);
    }
    let mut lane = Lane::new(q, None);
    assert_eq!(lane.params().len(), 256);
    assert!(lane.params().iter().all(| b | * b == 0));
    lane.params_mut()[0] = 7;
    lane.ensure_workspace(8);
    lane.workspace_mut()[3] = 9;
    lane.ensure_workspace(4);
    assert_eq!(lane.workspace().len(), 8);
    lane.ensure_workspace(16);
    assert_eq!(lane.workspace() [3], 9);
    assert_eq!(lane.workspace() [15], 0);
    assert_eq!(lane.params().len(), 256);
    assert!(lane.stream().is_none());
    assert_eq!(lane.kind(), LaneKind::Query);
    assert_eq!(lane.device(), DeviceHandle::CpuHandle);
}
