use crate::a::transfer_config::TransferConfig;
use std::default::Default;

impl Default for TransferConfig {
    fn default() -> Self {
        TransferConfig {
            align: DEFAULT_ALIGN,
        }
    }
}

const DEFAULT_ALIGN: u64 = 16;
