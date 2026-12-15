use crate::a::d_type::DType;
use half::f16;

pub(crate) fn quantize(dtype: DType, x: f32) -> f32 {
        match dtype {
            DType::F16 => f16::from_f32(x).to_f32(),
            _ => x,
        }
    }
