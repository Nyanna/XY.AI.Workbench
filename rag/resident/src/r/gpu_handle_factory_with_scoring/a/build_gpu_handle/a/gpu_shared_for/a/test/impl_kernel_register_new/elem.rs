use crate::a::d_type_d::DTypeD;

pub(crate) fn elem(dtype: DTypeD) -> usize {
        match dtype {
            DTypeD::F32 => 4,
            DTypeD::F16 => 2,
            other => panic!("unexpected dtype {other:?}"),
        }
    }
