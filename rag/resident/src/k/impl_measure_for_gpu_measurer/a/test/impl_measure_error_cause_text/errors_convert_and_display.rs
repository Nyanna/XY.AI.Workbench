use crate::d::bench_error::BenchError;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::e::measure_error::MeasureError;
use std::clone::Clone;
use std::convert::From;
use std::convert::Into;
use std::string::ToString;
use crate::d::bench_error::BenchError::TooManyQueries;
use crate::d::gpu_kernel_error::GpuKernelError::InvalidParams;
use crate::e::measure_error::MeasureError::Bench;
use crate::e::measure_error::MeasureError::Capability;
use crate::e::measure_error::MeasureError::Compute;
use crate::e::measure_error::MeasureError::Config;
use crate::e::measure_error::MeasureError::Gpu;
use crate::e::measure_error::MeasureError::NoSamples;
use crate::e::measure_error::MeasureError::Rig;

#[test]
fn errors_convert_and_display() {
    let bench = TooManyQueries {
        requested: 9,
        max: 4,
    };
    assert_eq!(MeasureError::from(bench.clone()), MeasureError::Bench(bench.clone()));
    let gpu = InvalidParams("x".to_string());
    assert_eq!(MeasureError::from(gpu.clone()), MeasureError::Gpu(gpu));
    let all = [
        Capability("c".into()),
        Config("c".into()),
        NoSamples,
        Bench(bench),
        Gpu(InvalidParams("x".into())),
        Rig("r".into()),
        Compute("c".into()),
    ];
    for e in &all {
        assert!(! e.to_string().is_empty());
        assert!(! e.cause_text().is_empty());
    }
    assert_eq!(MeasureError::Rig("device lost".into()).cause_text(), "device lost");
}
