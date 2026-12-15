use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;

impl Encoder {
    pub(crate) fn storage_dtype(&self) -> DTypeD {
        self.storage_dtype
    }
}
