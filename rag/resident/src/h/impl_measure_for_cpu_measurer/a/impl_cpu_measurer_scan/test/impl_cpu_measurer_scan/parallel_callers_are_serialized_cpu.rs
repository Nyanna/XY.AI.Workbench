use crate::c::combination::Combination;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::combo_cpu::comboCpu;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::plain_cpu::plainCpu;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn parallel_callers_are_serializedCpu() {
    let m = Arc::new(plainCpu(2));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let m = Arc::clone(&m);
            std::thread::spawn(move || m.deviation(&comboCpu("2")).unwrap())
        })
        .collect();
    for h in handles {
        assert!(matches!(h.join().unwrap(), DeviationOutcome::Measured { .. }));
    }
}
