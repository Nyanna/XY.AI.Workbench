use crate::d::built_encoder::BuiltEncoder;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;

impl BuiltEncoder {
    pub(crate) fn storage_dtype(&self) -> DTypeD {
        self.encoder.storage_dtype()
    }
}
