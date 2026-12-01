use crate::e::device_result::DeviceResult;
use crate::d::tensor_ref::TensorRef;
use std::clone::Clone;

/// Outcome of materialization.
#[derive(Clone, Debug)]
pub(crate) enum Materialized {
    /// In host memory; independent copy.
    Host(TensorRef),
    /// Still in VRAM; the unchanged device result.
    Device(DeviceResult),
}
