use crate::a::d_type::DType;
use std::iter::Iterator;
use std::vec::Vec;
use half::f16;

pub(crate) fn encodeEncode(dtype: DType, v: &[f32]) -> Vec<u8> {
        match dtype {
            DType::F32 => v.iter().flat_map(|x| x.to_ne_bytes()).collect(),
            DType::F16 => {
                v.iter()
                    .flat_map(|x| f16::from_f32(*x).to_bits().to_ne_bytes())
                    .collect()
            }
            other => panic!("unexpected dtype {other:?}"),
        }
    }
