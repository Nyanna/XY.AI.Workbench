use crate::d::built_encoder::BuiltEncoder;
use crate::a::device_kind::DeviceKind as DeviceClass;

impl BuiltEncoder {
    pub(crate) fn device_class(&self) -> DeviceClass {
        self.device_class
    }
}
