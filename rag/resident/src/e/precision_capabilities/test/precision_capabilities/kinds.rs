use crate::a::device_kind::DeviceKind;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;

pub(crate) const KINDS: [DeviceKind; 2] = [CpuKind, GpuKind];
