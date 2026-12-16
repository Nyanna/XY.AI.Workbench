use crate::a::d_type_d::DTypeD;

pub(crate) const ALL_DTYPES: [DTypeD; 6] = [
    DTypeD::F32,
    DTypeD::F16,
    DTypeD::BF16,
    DTypeD::U8,
    DTypeD::U32,
    DTypeD::I64,
];
