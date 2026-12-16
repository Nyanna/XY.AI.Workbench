use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::gpu_rig::GpuRig;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::e::measure_error::MeasureError;
use crate::e::timing_mark::TimingMark;
use crate::k::impl_measure_for_gpu_measurer::a::event_error_fn::event_error;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl<const DIM: usize> GpuMeasurer<DIM> {
    /// One `dense_dot` launch. The predecessor is complete before the launch; the launch is
    /// complete when this returns. Returns the event time of the launch if `timed`.
    pub(crate) fn launch(
        &self,
        st: &mut GpuStateGpu,
        dtype: DTypeD,
        params: &KernelParams,
        timed: bool,
    ) -> Result<f64, MeasureError> {
        if let Some(previous) = st.in_flight.take() {
            previous.wait().map_err(event_error)?;
        }
        let acked = if self.kernels.launched() == 0 {
            0
        } else {
            self.rig.ack_completed().map_err(MeasureError::Rig)?
        };
        let start = if timed {
            Some(self.rig.mark(&st.lane).map_err(MeasureError::Rig)?)
        } else {
            None
        };
        let done = self.kernels.dense_dot(&mut st.lane, dtype, params, acked)?;
        let Some(start) = start else {
            st.in_flight = Some(done.clone());
            done.wait().map_err(event_error)?;
            st.in_flight = None;
            return Ok(0.0);
        };
        let end = self.rig.mark(&st.lane).map_err(MeasureError::Rig)?;
        st.in_flight = Some(end.event.clone());
        end.event.wait().map_err(event_error)?;
        st.in_flight = None;
        let ns = self.rig.elapsed_ns(&start, &end).map_err(MeasureError::Rig)?;
        if !ns.is_finite() || ns < 0.0 {
            return Err(MeasureError::Rig(format!("invalid elapsed time {ns} ns")));
        }
        Ok(ns)
    }
}
