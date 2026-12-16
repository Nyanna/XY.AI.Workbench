use crate::a::d_type_d::DTypeD;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::gpu_rig::GpuRig;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::a::kernel_params::KernelParams;
use crate::e::measure_error::MeasureError;
use crate::a::lock::lock;
use crate::e::measure_error::MeasureError::Rig;
use std::result::Result;
use std::vec::Vec;

impl<const DIM: usize> GpuMeasurer<DIM> {
    pub(crate) fn execute(&self, dtype: DTypeD, n: usize) -> Result<Vec<f32>, MeasureError> {
        let params = self
            .rig
            .kernel_params(dtype, n, 0..self.docs)
            .map_err(Rig)?;
        {
            let mut st = lock(&self.state);
            self.launch(&mut st, dtype, &params, false)?;
        }
        self.rig.read_scores(n).map_err(Rig)
    }
}
