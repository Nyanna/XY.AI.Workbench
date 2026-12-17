use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use std::clone::Clone;

pub(crate) fn with_dtype(desc: &ModelDescriptor, dtype: DTypeD) -> ModelDescriptor {
    let mut d = desc.clone();
    d.compute_dtypes = ComputeDTypes {
        cpu: dtype,
        gpu: dtype,
    };
    d
}
