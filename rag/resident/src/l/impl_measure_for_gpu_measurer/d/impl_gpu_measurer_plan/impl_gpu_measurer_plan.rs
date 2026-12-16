use crate::a::d_type_d::DTypeD;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use crate::a::plan::Plan;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl<const DIM: usize> GpuMeasurer<DIM> {
    pub(crate) fn plan(&self, key: &(String, usize), dtype: DTypeD) -> Result<Plan, MeasureError> {
        if let Some(plan) = lock(&self.state).plans.get(key).copied() {
            return Ok(plan);
        }
        let t_pass = self.timed_launch(dtype, key.1, 0..self.docs)?;
        let plan = Plan::from_pass(
            t_pass,
            self.docs,
            self.cfg.window_ns,
            self.cfg.chunk_budget_ns,
        );
        lock(&self.state).plans.insert(key.clone(), plan);
        Ok(plan)
    }
}
