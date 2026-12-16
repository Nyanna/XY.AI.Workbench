use half::f16;
use std::array::from_fn;
use crate::a::compensated::COMPENSATED;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::b::cpu_scoring_measure::CpuScoringMeasure;
use crate::a::d_type_d::DTypeD;
use crate::a::fp32::FP32;
use crate::a::kernel_error::KernelError;
use crate::a::rows_cpu::ROWSCpu;
use std::iter::Iterator;
use std::ops::Fn;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::time::Instant;

impl CpuScoringMeasure {
    pub(crate) fn new(dim: usize, registry: &CpuKernelRegister) -> Result<Self, String> {
        let now = Instant::now();
        let load = |name| {
            registry
                .request_at(name, DTypeD::F32, now)
                .map_err(|error| format!("loading {name} for calibration: {error:?}"))
        };
        let queries = from_fn(|q| {
            (0..dim)
                .map(|i| (((i * (11 + q * 2) + q) % 97) as f32 - 48.0) / 97.0)
                .collect()
        });
        let rows = (0..dim * ROWSCpu)
            .map(|i| {
                let value = (((i * 17 + i / dim * 23) % 127) as f32 - 63.0) / 127.0;
                f16::from_f32(value).to_f32()
            })
            .collect();
        Ok(Self {
            kernels: [load(FP32)?, load(COMPENSATED)?],
            queries,
            rows,
        })
    }
}
