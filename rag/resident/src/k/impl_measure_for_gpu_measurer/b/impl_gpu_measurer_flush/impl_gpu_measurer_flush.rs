use crate::e::measure_error::MeasureError::Rig;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::k::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::GPU_FLUSH_BYTES;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::gpu_rig::GpuRig;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::e::lane::Lane;
use crate::e::measure_error::MeasureError;
use crate::k::impl_measure_for_gpu_measurer::a::event_error_fn::event_error;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;

impl<const DIM: usize> GpuMeasurer<DIM> {
    pub(crate) fn flush(&self) -> Result<(), MeasureError> {
        let mut st = lock(&self.state);
        if let Some(previous) = st.in_flight.take() {
            previous.wait().map_err(event_error)?;
        }
        let event = self
            .rig
            .flush_cache(&mut st.lane, GPU_FLUSH_BYTES)
            .map_err(Rig)?;
        st.in_flight = Some(event.clone());
        event.wait().map_err(event_error)?;
        st.in_flight = None;
        Ok(())
    }
}
