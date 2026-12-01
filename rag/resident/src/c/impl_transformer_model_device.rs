use crate::a::device_handle::DeviceHandle;
use crate::b::transformer_model::TransformerModel;

impl TransformerModel {
    pub(crate) fn device(&self) -> DeviceHandle {
        self.handle
    }
}
