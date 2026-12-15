use crate::a::d_type_d::DTypeD;

impl DTypeD {
    pub(crate) const fn size_in_bytes(self) -> usize {
        match self {
            DTypeD::F32 => 4,
            DTypeD::F16 => 2,
            DTypeD::BF16 => 2,
            DTypeD::U8 => 1,
            DTypeD::U32 => 4,
            DTypeD::I64 => 8,
        }
    }
}
