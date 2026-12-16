use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::i::dense_measure::DenseMeasure;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::a::kernel_params::KernelParams;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::e::measure_error::MeasureError;
use crate::b::region_handle::RegionHandle;
use crate::l::dense_dot_for_dim::dense_dot_for_dim::dense_dot_for_dim;
use crate::a::lock::lock;
use crate::e::measure_error::MeasureError::Rig;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Instant;

impl DenseMeasure {
    pub(crate) fn launch(&self) -> Result<f64, MeasureError> {
        self.workspace
            .region
            .write(self.region.offset() as usize + self.offsets[1], &[0; 16])
            .map_err(|error| Rig(error.to_string()))?;
        let mut lane = lock(&self.lane);
        self.in_flight.store(true, Relaxed);
        let started = Instant::now();
        dense_dot_for_dim(self.dim, &self.kernels, &mut lane, DTypeD::F16, &self.params)
            .map_err(Rig)?
            .wait()
            .map_err(|error| Rig(format!("{error:?}")))?;
        self.in_flight.store(false, Relaxed);
        Ok(started.elapsed().as_secs_f64() * 1e9)
    }
}
