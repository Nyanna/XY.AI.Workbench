use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::transfer_config::TransferConfig;
use crate::j::impl_device_transfer_new::a::check_config::check_config;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn config_validationDevice() {
    for align in [1u64, 2, 4, 8, 16, 32, 64, 128, 256] {
        assert_eq!(check_config(& TransferConfig { align }), Ok(()), "{align}");
    }
    for align in [0u64, 3, 6, 12, 24, 255, 257, 384, 512, 1024] {
        assert_eq!(
            check_config(& TransferConfig { align }),
            Err(DeviceTransferError::InvalidConfig), "{align}"
        );
    }
}
