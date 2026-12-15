use crate::a::device_handle::DeviceHandle;
use crate::b::load_meter::LoadMeter;
use crate::a::resource_kind::ResourceKind;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::resource_kind::ResourceKind::Encoder;

pub(crate) fn meter() -> LoadMeter {
    LoadMeter::new(Encoder, GpuHandle(1), 8)
}
