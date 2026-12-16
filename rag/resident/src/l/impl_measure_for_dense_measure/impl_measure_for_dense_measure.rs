use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::c::combination::Combination;
use crate::i::dense_measure::DenseMeasure;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::rows_gpu::ROWSGpu;
use crate::b::region_handle::RegionHandle;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::convert::From;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl Measure for DenseMeasure {
    fn deviation(&self, _: &Combination) -> Result<DeviationOutcome, MeasureError> {
        self.launch()?;
        let mut bytes = [0; ROWSGpu * 4];
        self.workspace
            .region
            .read(self.region.offset() as usize + self.offsets[0], &mut bytes)
            .map_err(|error| MeasureError::Rig(error.to_string()))?;
        let mut deviation = 0.0f64;
        for (raw, expected) in bytes.chunks_exact(4).zip(self.expected) {
            let score = f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
            if !score.is_finite() {
                return Ok(DeviationOutcome::Incompatible {
                    validity: Validity {
                        kind: ValidityKind::NonFinite,
                        text: "non-finite dense dot score".to_string(),
                    },
                });
            }
            deviation = deviation.max(f64::from((score - expected).abs()));
        }
        Ok(DeviationOutcome::Measured {
            deviation,
            validity: Validity {
                kind: ValidityKind::Valid,
                text: String::new(),
            },
        })
    }

    fn time_probe(&self, _: &Combination) -> Result<TimeProbe, MeasureError> {
        self.launch().map(TimeProbe::Time)
    }
}
