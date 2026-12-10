use crate::b::load_meter::LoadMeter;
use crate::b::load_report::LoadReport;
use crate::c::load_reporting::LoadReporting;
use crate::a::state_load::StateLoad;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::meter::meter;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::secs::secs;
use std::clone::Clone;
use std::sync::Arc;
use std::thread;

#[test]
fn poisoned_lock_is_recoveredLoad() {
    let m = Arc::new(meter());
    let m2 = Arc::clone(&m);
    let _ = thread::spawn(move || {
            let _guard = m2.state.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert!(m.state.is_poisoned());
    m.set_capacity(3);
    m.record(10, secs(1));
    let r = m.report();
    assert_eq!(r.capacity, 3);
    assert_eq!(r.throughput, 10.0);
}
