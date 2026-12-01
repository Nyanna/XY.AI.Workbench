use crate::b::cpu_config::CpuConfig;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::b::hooks::Hooks;
use crate::e::measure_error::MeasureError;
use std::default::Default;

pub(crate) fn plainCpu(threads: usize) -> CpuMeasurer {
    CpuMeasurer::new(
            {
                let mut c = CpuConfig::new(1e-3);
                c.threads = threads;
                c
            },
            Hooks::default(),
        )
        .unwrap()
}
