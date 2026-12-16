use crate::a::launch_config::LaunchConfig;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

#[derive(Clone)]
pub(crate) struct CallGpu {
    pub(crate) symbol: String,
    pub(crate) cfg: LaunchConfig,
    pub(crate) paramsGpu: Vec<u8>,
}
