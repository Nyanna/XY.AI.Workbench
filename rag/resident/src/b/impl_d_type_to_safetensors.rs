use crate::a::d_type::DType;

impl DType {
    pub(crate) const fn to_safetensors(self) -> &'static str {
        match self {
            DType::F32 => "F32",
            DType::F16 => "F16",
            DType::BF16 => "BF16",
            DType::U8 => "U8",
            DType::U32 => "U32",
            DType::I64 => "I64",
        }
    }
}

#[cfg(test)]
#[path = "test/impl_d_type_to_safetensors.rs"]
mod tests;
