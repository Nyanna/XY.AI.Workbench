use crate::a::device_kind::DeviceKind::Cpu;
use crate::a::device_kind::DeviceKind::Gpu;
use crate::a::device_kind::DeviceKind;

pub(crate) const KINDS: [DeviceKind; 2] = [Cpu, Gpu];
