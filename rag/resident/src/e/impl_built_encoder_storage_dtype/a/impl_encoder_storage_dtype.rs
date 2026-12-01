use crate::a::d_type::DType;
use crate::c::encoder::Encoder;

impl Encoder {
    pub(crate) fn storage_dtype(&self) -> DType {
        self.storage_dtype
    }
}
