use crate::e::device_result::DeviceResult;
use crate::d::ram_data::RamData;
use std::clone::Clone;

/// Output of one step. `Device` only for steps with `materialize == false`.
#[derive(Debug, Clone)]
pub(crate) enum StepOutput {
    Ram(RamData),
    Device(DeviceResult),
}
