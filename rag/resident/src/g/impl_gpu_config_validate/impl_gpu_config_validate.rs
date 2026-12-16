use crate::f::gpu_error::GpuError::InvalidConfig;
use crate::a::d_type_d::DTypeD;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::a::lifecycle_config::LifecycleConfig;
use std::cmp::PartialOrd;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl GpuConfig {
    /// Checks in order; the first violation is returned.
    pub(crate) fn validate(&self) -> Result<(), GpuError> {
        let invalid = |text: String| Err(InvalidConfig(text));
        if !matches!(self.default_dtype, DTypeD::F16 | DTypeD::F32) {
            return invalid(
                format!("default dtype {:?} is neither F16 nor F32", self.default_dtype),
            );
        }
        if self.worker_lanes < 1 {
            return invalid("worker_lanes must be at least 1".to_string());
        }
        if self.upload_batch < 1 {
            return invalid("upload_batch must be at least 1".to_string());
        }
        let ram = self.lifecycle.ram_ttl();
        let vram = self.lifecycle.vram_ttl();
        if vram < ram.saturating_mul(2) {
            return invalid(
                format!("vram_ttl {vram:?} must be at least twice ram_ttl {ram:?}"),
            );
        }
        if self.vram_init_deadline < self.ram_init_deadline.saturating_mul(2) {
            return invalid(
                format!(
                    "vram_init_deadline {:?} must be at least twice ram_init_deadline {:?}",
                    self.vram_init_deadline, self.ram_init_deadline
                ),
            );
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "test/impl_gpu_config_validate.rs"]
mod tests;
