use crate::a::d_type_d::DTypeD;

impl DTypeD {
    pub(crate) const fn is_float(self) -> bool {
        matches!(self, DTypeD::F32 | DTypeD::F16 | DTypeD::BF16)
    }
}
