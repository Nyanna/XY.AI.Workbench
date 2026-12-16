use crate::a::d_type_d::DTypeD;
use crate::a::device_kind::DeviceKind;
use crate::a::device_kind::DeviceKind::Cpu;
use crate::a::device_kind::DeviceKind::Gpu;

/// Element types with a scoring kernel for the device kind, in fixed order.
pub(crate) fn scoring_dtypes(kind: DeviceKind) -> &'static [DTypeD] {
    match kind {
        Cpu => &[DTypeD::F32],
        Gpu => &[DTypeD::F32, DTypeD::F16],
        #[allow(unreachable_patterns)]
        _ => &[],
    }
}

#[cfg(test)]
#[path = "test/scoring_dtypes.rs"]
mod tests;
