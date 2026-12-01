use crate::d::bench_error::BenchError;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::e::measure_error::MeasureError;
use std::clone::Clone;
use std::convert::From;
use std::convert::Into;
use std::string::ToString;

#[test]
fn errors_convert_and_display() {
    let bench = BenchError::TooManyQueries {
        requested: 9,
        max: 4,
    };
    assert_eq!(MeasureError::from(bench.clone()), MeasureError::Bench(bench.clone()));
    let gpu = GpuKernelError::InvalidParams("x".to_string());
    assert_eq!(MeasureError::from(gpu.clone()), MeasureError::Gpu(gpu));
    let all = [
        MeasureError::Capability("c".into()),
        MeasureError::Config("c".into()),
        MeasureError::NoSamples,
        MeasureError::Bench(bench),
        MeasureError::Gpu(GpuKernelError::InvalidParams("x".into())),
        MeasureError::Rig("r".into()),
        MeasureError::Compute("c".into()),
    ];
    for e in &all {
        assert!(! e.to_string().is_empty());
        assert!(! e.cause_text().is_empty());
    }
    assert_eq!(MeasureError::Rig("device lost".into()).cause_text(), "device lost");
}
