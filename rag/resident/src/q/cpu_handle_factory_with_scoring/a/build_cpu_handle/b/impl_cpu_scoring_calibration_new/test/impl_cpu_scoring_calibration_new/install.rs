use crate::f::active_calibration::ActiveCalibration;
use crate::a::compensated::COMPENSATED;
use crate::c::calibration_config::CalibrationConfig;
use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_request::CalibrationRequest;
use crate::c::capability_set::CapabilitySet;
use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::a::fp32::FP32;
use crate::a::fingerprint::Fingerprint;
use crate::a::kernel::KERNEL;
use crate::a::max_deviation_cpu::MAX_DEVIATIONCpu;
use crate::g::measure_backend::MeasureBackend;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::name::Name;
use crate::b::persist_error::PersistError;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::g::resource_calibration::ResourceCalibration;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_scoring_calibration_new::impl_cpu_scoring_calibration_new::tests::script::Script;
use crate::h::calibrate_record::calibrate_record::calibrate_record;
use std::clone::Clone;
use std::convert::Into;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::Arc;
use std::time::Duration;

pub(crate) fn install(scorer: &CpuScoringCalibration, fast_error: f64, tie: bool) {
    scorer
        .state
        .activate(|fingerprint| {
            let mut capabilities = CapabilitySet::new();
            capabilities.add(KERNEL, FP32);
            capabilities.add(KERNEL, COMPENSATED);
            let mut record = calibrate_record(
                    &CalibrationRequest {
                        fingerprint: fingerprint.clone(),
                        model: (*scorer.model).clone(),
                        capabilities,
                        backend: Arc::new(
                            MeasureBackend::new(Arc::new(Script { fast_error })),
                        ),
                        config: CalibrationConfig {
                            max_deviation: MAX_DEVIATIONCpu,
                            full_product: true,
                            backoff: Duration::ZERO,
                            ..CalibrationConfig::default()
                        },
                    },
                )
                .map_err(|error| error.to_string())?;
            if tie {
                assert_eq!(record.profiles.len(), 2);
                record.profiles[1].position = Precision::new(254);
            }
            record
                .profiles
                .push(PrecisionProfile {
                    position: Precision::new(127),
                    config: [(KERNEL.into(), "incompatible_kernel".into())]
                        .into_iter()
                        .collect(),
                });
            Ok(record)
        })
        .unwrap();
}
