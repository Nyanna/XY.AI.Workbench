use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::g::lane_pool::LanePool;
use std::time::Duration;
use std::time::Instant;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::lane_kind::LaneKind::Query;

#[test]
fn the_most_recently_used_lane_is_taken_first() {
    let pool = LanePool::new(
        LaneConfig::preset(Query, CpuHandle),
        Duration::from_secs(60),
    );
    let mut a = pool.take();
    a.ensure_workspace(8);
    let mut b = pool.take();
    b.ensure_workspace(16);
    let now = Instant::now();
    pool.give_back(a, now);
    pool.give_back(b, now);
    assert_eq!(pool.take().workspace.len(), 16);
    assert_eq!(pool.take().workspace.len(), 8);
    assert_eq!(pool.take().workspace.len(), 0);
    assert_eq!(pool.idle_lanes(), 0);
}
