use crate::a::device_handle::DeviceHandle;
use crate::b::load_meter::LoadMeter;
use crate::a::resource_kind::ResourceKind;

pub(crate) fn meter() -> LoadMeter {
    LoadMeter::new(ResourceKind::Encoder, DeviceHandle::Gpu(1), 8)
}
