use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::g::lane_pool::LanePool;
use std::ops::Add;
use std::time::Duration;
use std::time::Instant;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::lane_kind::LaneKind::Query;

#[test]
fn lanes_unused_beyond_the_ttl_are_dropped() {
    let pool = LanePool::new(
        LaneConfig::preset(Query, CpuHandle),
        Duration::from_millis(50),
    );
    let t0 = Instant::now();
    let a = pool.take();
    let b = pool.take();
    pool.give_back(a, t0);
    pool.give_back(b, t0);
    assert_eq!(pool.idle_lanes(), 2);
    let reused = pool.take();
    pool.give_back(reused, t0 + Duration::from_millis(40));
    assert_eq!(pool.idle_lanes(), 2);
    let reused = pool.take();
    pool.give_back(reused, t0 + Duration::from_millis(100));
    assert_eq!(pool.idle_lanes(), 1);
}
