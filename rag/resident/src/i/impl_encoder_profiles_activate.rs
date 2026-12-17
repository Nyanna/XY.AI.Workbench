use crate::a::axis::AXIS;
use crate::f::active_calibration::ActiveCalibration;
use crate::a::batch::Batch;
use crate::c::calibration_config::CalibrationConfig;
use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_request::CalibrationRequest;
use crate::c::capability_set::CapabilitySet;
use crate::a::d_type_d::DTypeD;
use crate::b::encoder_measure::EncoderMeasure;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::a::fixture_shapes::FIXTURE_SHAPES;
use crate::a::fingerprint::Fingerprint;
use crate::a::max_deviation::MAX_DEVIATION;
use crate::g::measure_backend::MeasureBackend;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::persist_error::PersistError;
use crate::g::resource_calibration::ResourceCalibration;
use crate::h::calibrate_record::calibrate_record::calibrate_record;
use crate::a::d_type_d::DTypeD::F32;
use std::clone::Clone;
use std::cmp::Ord;
use std::convert::From;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Deref;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::time::Duration;
use std::vec::Vec;

impl EncoderProfiles {
    pub(crate) fn activate<F>(&self, execute: F) -> Result<(), String>
    where
        F: Fn(DTypeD, &Batch) -> Result<Vec<Vec<f32>>, String> + Send + Sync + 'static,
    {
        self.cache
            .activate(|fingerprint| {
                let mut capabilities = CapabilitySet::new();
                capabilities.add(AXIS, "f32");
                if self.fp16 {
                    capabilities.add(AXIS, "f16");
                }
                let fixtures: Vec<_> = FIXTURE_SHAPES
                    .into_iter()
                    .map(|(rows, seq_len)| {
                        let seq_len = seq_len.min(self.model.max_seq_len);
                        Batch {
                            rows,
                            seq_len,
                            input_ids: (0..rows * seq_len)
                                .map(|i| (16 + i % 97) as u32)
                                .collect(),
                            attention_mask: (0..rows * seq_len)
                                .map(|i| u32::from(
                                    i % seq_len < seq_len.saturating_sub(i / seq_len),
                                ))
                                .collect(),
                            positions: (0..rows as u32).collect(),
                        }
                    })
                    .collect();
                let reference = fixtures
                    .iter()
                    .map(|batch| execute(F32, batch))
                    .collect::<Result<Vec<_>, _>>()?;
                let measure = EncoderMeasure {
                    execute,
                    fixtures,
                    reference,
                    dimension: self.model.dimension,
                };
                calibrate_record(
                        &CalibrationRequest {
                            fingerprint: fingerprint.clone(),
                            model: (*self.model).clone(),
                            capabilities,
                            backend: Arc::new(MeasureBackend::new(Arc::new(measure))),
                            config: CalibrationConfig {
                                max_deviation: MAX_DEVIATION,
                                full_product: true,
                                max_attempts: 4,
                                max_duration: Some(Duration::from_secs(3)),
                                total_budget: Some(Duration::from_secs(12)),
                                ..CalibrationConfig::default()
                            },
                        },
                    )
                    .map_err(|error| format!("encoder calibration: {error}"))
            })?;
        Ok(())
    }
}
