use crate::a::device_handle::DeviceHandle;
use crate::b::load_meter::LoadMeter;
use crate::b::load_report::LoadReport;
use crate::c::load_reporting::LoadReporting;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::secs::secs;
use std::clone::Clone;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::resource_kind::ResourceKind::Index;
use std::thread::spawn;

#[test]
fn concurrent_records_all_count() {
    let m = Arc::new(
        LoadMeter::with_alpha(Index, CpuHandle, 0, 0.5),
    );
    let mut handles = Vec::new();
    for i in 0..8usize {
        let m = Arc::clone(&m);
        handles
            .push(
                spawn(move || {
                    for _ in 0..1000 {
                        m.record(100, secs(1));
                        m.set_capacity(i);
                        let r = m.report();
                        assert!(r.throughput.is_finite() && r.throughput >= 0.0);
                        assert!(r.capacity < 8);
                    }
                }),
            );
    }
    for h in handles {
        h.join().unwrap();
    }
    assert!((m.throughput() - 100.0).abs() < 1e-9);
}
