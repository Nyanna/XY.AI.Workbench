use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::b::load_meter::LoadMeter;

pub(crate) fn meter() -> LoadMeter {
    LoadMeter::new(Encoder, Gpu(1), 8)
}
