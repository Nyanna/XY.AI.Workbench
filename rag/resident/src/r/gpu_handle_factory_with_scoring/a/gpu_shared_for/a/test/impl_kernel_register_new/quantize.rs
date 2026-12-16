use half::f16;
use crate::a::d_type_d::DTypeD;

pub(crate) fn quantize(dtype: DTypeD, x: f32) -> f32 {
        match dtype {
            DTypeD::F16 => f16::from_f32(x).to_f32(),
            _ => x,
        }
    }
