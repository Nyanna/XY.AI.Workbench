use crate::f::gpu_error::GpuError::InvalidConfig;
use crate::e::gpu_config::GpuConfig;
use std::result::Result::Err;
use std::string::String;

pub(crate) fn invalidConfig(cfg: &GpuConfig) -> String {
    match cfg.validate() {
        Err(InvalidConfig(text)) => text,
        other => panic!("expected InvalidConfig, got {other:?}"),
    }
}
