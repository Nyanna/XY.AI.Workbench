use crate::d::built_encoder::BuiltEncoder;
use crate::a::d_type::DType;
use crate::c::encoder::Encoder;

impl BuiltEncoder {
    pub(crate) fn storage_dtype(&self) -> DType {
        self.encoder.storage_dtype()
    }
}
