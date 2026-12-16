use crate::a::d_type_d::DTypeD;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::gpu_rig::GpuRig;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::a::kernel_params::KernelParams;
use crate::e::measure_error::MeasureError;
use crate::a::lock::lock;
use crate::e::measure_error::MeasureError::Rig;
use std::ops::Range;
use std::result::Result;

impl<const DIM: usize> GpuMeasurer<DIM> {
    pub(crate) fn timed_launch(
        &self,
        dtype: DTypeD,
        n: usize,
        slots: Range<u32>,
    ) -> Result<f64, MeasureError> {
        let params = self.rig.kernel_params(dtype, n, slots).map_err(Rig)?;
        let mut st = lock(&self.state);
        self.launch(&mut st, dtype, &params, true)
    }
}
