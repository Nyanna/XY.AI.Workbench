use crate::d::bench_error::BenchError;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::c::workload::Workload;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::plain_cpu::plainCpu;

#[test]
fn scan_matches_the_serial_reference_for_any_thread_count() {
    let serial = plainCpu(1);
    let reference = serial.workload.reference_scores(3).unwrap();
    assert_eq!(serial.scan(3).unwrap(), reference);
    for threads in [2, 3, 7] {
        let m = plainCpu(threads);
        assert_eq!(m.scan(3).unwrap(), reference, "threads = {threads}");
    }
}
