use crate::a::cpu_state::CpuState;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::b::gpu_state_device::GpuStateDevice;
use crate::c::inner_device::InnerDevice;
use crate::b::mock_state::MockState;
use crate::a::mock_status::MockStatus;
use crate::c::gpu_error_fn::gpu_error;
use crate::a::lock::lock;
use crate::c::mock_error::mock_error;
use std::clone::Clone;
use std::ops::Deref;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;

impl Event {
    pub(crate) fn is_complete(&self) -> Result<bool, EventError> {
        match &*self.inner {
            InnerDevice::Cpu(s) => Ok(*lock(&s.done)),
            InnerDevice::Gpu(g) => {
                if g.completed.load(Ordering::Acquire) {
                    return Ok(true);
                }
                match g.backend.query() {
                    Ok(true) => {
                        g.completed.store(true, Ordering::Release);
                        Ok(true)
                    }
                    Ok(false) => Ok(false),
                    Err(cause) => Err(gpu_error(g.device, cause)),
                }
            }
            InnerDevice::Mock(m) => {
                match &*lock(&m.status) {
                    MockStatus::Pending => Ok(false),
                    MockStatus::Complete => Ok(true),
                    MockStatus::Failed(c) => Err(mock_error(c.clone())),
                }
            }
        }
    }
}
