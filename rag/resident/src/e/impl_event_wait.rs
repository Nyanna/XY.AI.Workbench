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
use crate::a::mock_status::MockStatus::Complete;
use crate::a::mock_status::MockStatus::Failed;
use crate::a::mock_status::MockStatus::Pending;
use crate::c::inner_device::InnerDevice::Cpu;
use crate::c::inner_device::InnerDevice::Gpu;
use crate::c::inner_device::InnerDevice::Mock;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Release;

impl Event {
    pub(crate) fn wait(&self) -> Result<(), EventError> {
        match &*self.inner {
            Cpu(s) => {
                let mut done = lock(&s.done);
                while !*done {
                    done = s.cv.wait(done).unwrap_or_else(|e| e.into_inner());
                }
                Ok(())
            }
            Gpu(g) => {
                if g.completed.load(Acquire) {
                    return Ok(());
                }
                match g.backend.synchronize() {
                    Ok(()) => {
                        g.completed.store(true, Release);
                        Ok(())
                    }
                    Err(cause) => Err(gpu_error(g.device, cause)),
                }
            }
            Mock(m) => {
                let mut status = lock(&m.status);
                loop {
                    match &*status {
                        Pending => {
                            status = m
                                .cv
                                .wait(status)
                                .unwrap_or_else(|e| e.into_inner());
                        }
                        Complete => return Ok(()),
                        Failed(c) => return Err(mock_error(c.clone())),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "test/impl_event_wait.rs"]
mod tests;
