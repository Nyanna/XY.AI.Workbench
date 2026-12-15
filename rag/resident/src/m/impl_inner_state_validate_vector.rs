use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::a::slot_class::SlotClass;
use std::convert::TryFrom;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::e::gpu_manager_error::GpuManagerError::InvalidVector;
use crate::e::gpu_manager_error::GpuManagerError::TooManyTokens;

impl InnerState {
    /// Token count of a vector, or the reason it does not fit a slot.
    pub(crate) fn validate_vector(&self, len: usize) -> Result<u32, GpuManagerError> {
        if len % self.row_bytes != 0 {
            return Err(InvalidVector {
                len,
                row_bytes: self.row_bytes,
            });
        }
        let tokens = u32::try_from(len / self.row_bytes).unwrap_or(u32::MAX);
        let max = self.cfg.class.max_tokens();
        if tokens > max {
            return Err(TooManyTokens {
                tokens,
                max,
            });
        }
        Ok(tokens)
    }
}
