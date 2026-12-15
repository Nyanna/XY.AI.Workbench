use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use std::result::Result::Err;
use std::string::String;
use crate::f::gpu_error::GpuError::InvalidConfig;

pub(crate) fn invalidConfig(cfg: &GpuConfig) -> String {
    match cfg.validate() {
        Err(InvalidConfig(text)) => text,
        other => panic!("expected InvalidConfig, got {other:?}"),
    }
}
