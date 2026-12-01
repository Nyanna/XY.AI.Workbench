use crate::f::allocator::Allocator;
use crate::a::device_kind::DeviceKind;

impl Allocator {
    pub(crate) fn device_kind(&self) -> DeviceKind {
        self.device
    }
}
