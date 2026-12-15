use crate::a::d_type::DTypeD;
use crate::a::device_kind::DeviceKind;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;

/// Element types with a scoring kernel for the device kind, in fixed order.
pub(crate) fn scoring_dtypes(kind: DeviceKind) -> &'static [DTypeD] {
    match kind {
        CpuKind => &[DTypeD::F32],
        GpuKind => &[DTypeD::F32, DTypeD::F16],
        #[allow(unreachable_patterns)]
        _ => &[],
    }
}

#[cfg(test)]
#[path = "test/scoring_dtypes.rs"]
mod tests;
