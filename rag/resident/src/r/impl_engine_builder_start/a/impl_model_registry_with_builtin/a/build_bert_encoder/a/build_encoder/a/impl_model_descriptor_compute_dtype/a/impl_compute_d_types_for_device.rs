use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type::DType;
use crate::a::device_kind::DeviceKind as DeviceClass;

impl ComputeDTypes {
    pub(crate) const fn for_device(&self, class: DeviceClass) -> DType {
        match class {
            DeviceClass::Cpu => self.cpu,
            DeviceClass::Gpu => self.gpu,
        }
    }
}
