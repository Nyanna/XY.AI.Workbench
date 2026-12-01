use crate::a::d_type::DType;

pub(crate) fn elem(dtype: DType) -> usize {
        match dtype {
            DType::F32 => 4,
            DType::F16 => 2,
            other => panic!("unexpected dtype {other:?}"),
        }
    }
