use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::device_kind::DeviceKind as DeviceClass;

impl LoadedEncoder {
    pub(crate) fn device_class(&self) -> DeviceClass {
        self.class
    }
}
