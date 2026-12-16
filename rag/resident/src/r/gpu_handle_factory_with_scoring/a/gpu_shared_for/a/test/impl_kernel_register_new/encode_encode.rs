use half::f16;
use crate::a::d_type_d::DTypeD;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn encodeEncode(dtype: DTypeD, v: &[f32]) -> Vec<u8> {
        match dtype {
            DTypeD::F32 => v.iter().flat_map(|x| x.to_ne_bytes()).collect(),
            DTypeD::F16 => {
                v.iter()
                    .flat_map(|x| f16::from_f32(*x).to_bits().to_ne_bytes())
                    .collect()
            }
            other => panic!("unexpected dtype {other:?}"),
        }
    }
