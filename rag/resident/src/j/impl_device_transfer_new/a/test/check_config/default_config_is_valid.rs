use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::transfer_config::TransferConfig;
use crate::j::impl_device_transfer_new::a::check_config::check_config;
use std::default::Default;
use std::result::Result::Ok;

#[test]
fn default_config_is_valid() {
    let config = TransferConfig::default();
    assert_eq!(config.align, 16);
    assert_eq!(check_config(& config), Ok(()));
}
