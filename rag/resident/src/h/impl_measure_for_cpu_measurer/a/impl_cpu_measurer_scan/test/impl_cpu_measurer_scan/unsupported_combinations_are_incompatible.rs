use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::name::Name;
use crate::a::time_probe::TimeProbe;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::combo_cpu::comboCpu;
use crate::c::fp16::fp16;
use crate::c::int8::int8;
use crate::c::operands::operands;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::plain_cpu::plainCpu;
use crate::c::scoring_fn::scoring;
use std::result::Result::Err;

#[test]
fn unsupported_combinations_are_incompatible() {
    let m = plainCpu(1);
    let cases = [
        comboCpu("2").with(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16()).unwrap(),
        comboCpu("2").with(crate::c::operands::operands(), crate::c::int8::int8()).unwrap(),
        comboCpu("0"),
        comboCpu("33"),
        comboCpu("abc"),
        comboCpu("2").with_seq_lens(vec![4, 0]),
    ];
    for c in &cases {
        match m.deviation(c).unwrap() {
            DeviationOutcome::Incompatible { validity } => {
                assert_eq!(validity.kind, ValidityKind::Degenerate);
                assert!(! validity.text.is_empty());
            }
            other => panic!("unexpected {other:?} for {c}"),
        }
        assert!(matches!(m.time_probe(c), Err(MeasureError::Config(_))), "{c}");
    }
    match m
        .deviation(&comboCpu("2").with(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16()).unwrap())
        .unwrap()
    {
        DeviationOutcome::Incompatible { validity } => {
            assert!(validity.text.contains("scoring"))
        }
        other => panic!("unexpected {other:?}"),
    }
}
