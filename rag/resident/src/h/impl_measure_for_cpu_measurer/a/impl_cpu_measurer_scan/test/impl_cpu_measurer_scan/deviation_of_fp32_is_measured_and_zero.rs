use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::name::Name;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::combo_cpu::comboCpu;
use crate::c::fp32::fp32;
use crate::c::operands::operands;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::plain_cpu::plainCpu;
use crate::c::scoring_fn::scoring;

#[test]
fn deviation_of_fp32_is_measured_and_zero() {
    let m = plainCpu(2);
    let first = m.deviation(&comboCpu("4")).unwrap();
    match &first {
        DeviationOutcome::Measured { deviation, validity } => {
            assert_eq!(* deviation, 0.0);
            assert_eq!(validity.kind, ValidityKind::Valid);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(m.deviation(& comboCpu("4")).unwrap(), first);
    let explicit = comboCpu("4")
        .with(crate::c::scoring_fn::scoring(), crate::c::fp32::fp32())
        .unwrap()
        .with(crate::c::operands::operands(), crate::c::fp32::fp32())
        .unwrap();
    assert!(
        matches!(m.deviation(& explicit).unwrap(), DeviationOutcome::Measured { .. })
    );
}
