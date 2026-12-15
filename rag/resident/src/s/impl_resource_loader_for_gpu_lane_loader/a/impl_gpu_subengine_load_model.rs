use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use log::warn;
use std::cmp::PartialOrd;
use std::mem::drop;
use std::result::Result::Err;
use std::result::Result;
use std::time::Instant;
use crate::f::gpu_error::GpuError::Lifecycle;

impl GpuSubengine {
    /// Runs the ticket of `request_model` on the caller's thread.
    pub(crate) fn load_model(
        &self,
        model: &ModelId,
        ticket: LoadTicket<LoadedEncoder>,
        now: Instant,
    ) -> Result<(), GpuError> {
        if let Err(e) = self.model_key(model) {
            drop(ticket);
            return Err(e);
        }
        let started = Instant::now();
        let outcome = ticket.run(now).map_err(Lifecycle);
        let took = started.elapsed();
        if took > self.cfg.vram_init_deadline {
            warn!(
                "gpu:{}: loading model {model} took {took:?}, deadline {:?}", self.info
                .ordinal, self.cfg.vram_init_deadline
            );
        }
        outcome
    }
}

#[cfg(test)]
#[path = "test/impl_gpu_subengine_load_model.rs"]
mod tests;
