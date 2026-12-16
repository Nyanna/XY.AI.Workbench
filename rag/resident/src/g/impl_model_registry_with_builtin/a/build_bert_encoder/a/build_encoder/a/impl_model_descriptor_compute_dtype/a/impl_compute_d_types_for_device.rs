use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type_d::DTypeD;
use crate::a::device_kind::DeviceKind as DeviceClass;

impl ComputeDTypes {
    pub(crate) const fn for_device(&self, class: DeviceClass) -> DTypeD {
        match class {
            DeviceClass::Cpu => self.cpu,
            DeviceClass::Gpu => self.gpu,
        }
    }
}
