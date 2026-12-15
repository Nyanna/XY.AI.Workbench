use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type::DType;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;

impl ComputeDTypes {
    pub(crate) const fn for_device(&self, class: DeviceClass) -> DType {
        match class {
            CpuKind => self.cpu,
            GpuKind => self.gpu,
        }
    }
}
