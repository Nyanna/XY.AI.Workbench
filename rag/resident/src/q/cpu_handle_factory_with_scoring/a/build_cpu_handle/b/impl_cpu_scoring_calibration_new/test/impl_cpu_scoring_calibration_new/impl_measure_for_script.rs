use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::a::fp32::FP32;
use crate::a::kernel::KERNEL;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::name::Name;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_scoring_calibration_new::impl_cpu_scoring_calibration_new::tests::script::Script;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::c::deviation_outcome::DeviationOutcome::Measured;
use crate::a::time_probe::TimeProbe::Time;
use crate::a::validity_kind::ValidityKind::Valid;
use std::cmp::PartialEq;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl Measure for Script {
    fn deviation(&self, combo: &Combination) -> Result<DeviationOutcome, MeasureError> {
        let fast = combo.values.get(KERNEL).unwrap().as_str() == FP32;
        Ok(Measured {
            deviation: if fast { self.fast_error } else { 0.0 },
            validity: Validity {
                kind: Valid,
                text: String::new(),
            },
        })
    }

    fn time_probe(&self, combo: &Combination) -> Result<TimeProbe, MeasureError> {
        let fast = combo.values.get(KERNEL).unwrap().as_str() == FP32;
        Ok(Time(if fast { 100.0 } else { 400.0 }))
    }
}
