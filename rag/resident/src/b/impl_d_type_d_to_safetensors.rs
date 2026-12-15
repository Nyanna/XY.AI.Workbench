use crate::a::d_type_d::DTypeD;

impl DTypeD {
    pub(crate) const fn to_safetensors(self) -> &'static str {
        match self {
            DTypeD::F32 => "F32",
            DTypeD::F16 => "F16",
            DTypeD::BF16 => "BF16",
            DTypeD::U8 => "U8",
            DTypeD::U32 => "U32",
            DTypeD::I64 => "I64",
        }
    }
}

#[cfg(test)]
#[path = "test/impl_d_type_d_to_safetensors.rs"]
mod tests;
