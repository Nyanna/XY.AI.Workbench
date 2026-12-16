use crate::a::device_kind::DeviceKind;
use crate::a::device_kind::DeviceKind::Cpu;
use crate::a::device_kind::DeviceKind::Gpu;

pub(crate) const KINDS: [DeviceKind; 2] = [Cpu, Gpu];
