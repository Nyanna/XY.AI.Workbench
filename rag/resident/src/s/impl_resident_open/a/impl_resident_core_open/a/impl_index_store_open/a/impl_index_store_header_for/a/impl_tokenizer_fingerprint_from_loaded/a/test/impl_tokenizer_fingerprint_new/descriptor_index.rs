use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use std::string::ToString;

pub(crate) fn descriptorIndex() -> ModelDescriptor {
    let mut d = ModelDescriptor::e5_small_repo_default(DTypeD::F16);
    d.query_prefix = "query: ".to_string();
    d.passage_prefix = "passage: ".to_string();
    d.compute_dtypes = ComputeDTypes {
        cpu: DTypeD::F32,
        gpu: DTypeD::F16,
    };
    d
}
