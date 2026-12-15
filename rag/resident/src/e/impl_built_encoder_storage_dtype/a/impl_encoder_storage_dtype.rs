use crate::a::d_type::DTypeD;
use crate::c::encoder::Encoder;

impl Encoder {
    pub(crate) fn storage_dtype(&self) -> DTypeD {
        self.storage_dtype
    }
}
