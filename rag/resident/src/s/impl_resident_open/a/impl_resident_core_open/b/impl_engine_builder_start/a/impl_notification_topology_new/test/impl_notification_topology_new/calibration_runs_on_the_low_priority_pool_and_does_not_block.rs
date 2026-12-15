use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::f::calibration_report::CalibrationReport;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::d_type_d::DTypeD;
use crate::a::job_error::JobError;
use crate::d::job_future::JobFuture;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::probe_backend::ProbeBackend;
use crate::a::target_calibration::TargetCalibration;
use crate::a::lock::lock;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::quick_calibration::quick_calibration;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::time::Duration;
use std::time::Instant;

#[test]
fn calibration_runs_on_the_low_priority_pool_and_does_not_block() {
    let sub = sub();
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let backend = ProbeBackend::new(Some(Arc::clone(&gate)), false);
    let descriptor = Arc::new(ModelDescriptor::e5_small_repo_default(DTypeD::F32));
    let started = Instant::now();
    let future = sub
        .calibrate(Arc::clone(&descriptor), backend.clone(), quick_calibration())
        .unwrap();
    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(! future.is_done());
    *lock(&gate.0) = true;
    gate.1.notify_all();
    let report = future.wait().unwrap().unwrap();
    assert_eq!(report.target.subengine, "cpu0");
    assert_eq!(report.target.model_id, descriptor.model_id);
    assert!(report.product_size >= 1);
    let threads = lock(&backend.threads);
    assert!(! threads.is_empty());
    for name in threads.iter() {
        let name = name.as_deref().unwrap_or_default();
        assert!(name.starts_with("cpu0-calib"), "ran on {name}");
    }
}
