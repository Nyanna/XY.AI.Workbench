use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::transfer_config::TransferConfig;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::e::device_transfer_error::DeviceTransferError::InvalidConfig;

pub(crate) fn check_config(config: &TransferConfig) -> Result<(), DeviceTransferError> {
    if (1..=MAX_ALIGNDeviceTransfer).contains(&config.align) && config.align.is_power_of_two() {
        Ok(())
    } else {
        Err(InvalidConfig)
    }
}

pub(crate) const MAX_ALIGNDeviceTransfer: u64 = 256;

#[cfg(test)]
#[path = "test/check_config.rs"]
mod tests;
