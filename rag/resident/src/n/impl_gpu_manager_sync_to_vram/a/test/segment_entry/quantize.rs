use crate::a::d_type::DType;

pub(crate) fn quantize(dtype: DType, x: f32) -> f32 {
        match dtype {
            DType::F16 => half::f16::from_f32(x).to_f32(),
            _ => x,
        }
    }
