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
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::quick_calibration::quick_calibration;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::clone::Clone;
use std::option::Option::None;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn calibration_errors_and_panics_reach_the_future() {
    let sub = sub();
    let backend = ProbeBackend::new(None, true);
    let descriptor = Arc::new(ModelDescriptor::e5_small_repo_default(DTypeD::F32));
    let panicked = sub
        .calibrate(Arc::clone(&descriptor), backend, quick_calibration())
        .unwrap();
    assert!(
        matches!(panicked.wait(), Err(crate::a::job_error::JobError::Panicked(ref
        m)) if m.contains("probe failed"))
    );
    let mut invalid = ModelDescriptor::e5_small_repo_default(DTypeD::F32);
    invalid.dimension = 0;
    let failed = sub
        .calibrate(
            Arc::new(invalid),
            ProbeBackend::new(None, false),
            quick_calibration(),
        )
        .unwrap();
    assert!(matches!(failed.wait().unwrap(), Err(CalibrationError::Model(_))));
    let again = sub
        .calibrate(descriptor, ProbeBackend::new(None, false), quick_calibration())
        .unwrap();
    assert!(again.wait().unwrap().is_ok());
}
