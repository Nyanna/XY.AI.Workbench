use crate::a::d_type_d::DTypeD;

pub(crate) fn dtype_name(dtype: DTypeD) -> &'static str {
    match dtype {
        DTypeD::F32 => "f32",
        DTypeD::F16 => "f16",
        DTypeD::BF16 => "bf16",
        DTypeD::U8 => "u8",
        DTypeD::U32 => "u32",
        DTypeD::I64 => "i64",
    }
}
