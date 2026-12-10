use crate::a::d_type::DType;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::e::impl_model_descriptor_e5_small_repo_default::impl_model_descriptor_e5_small_repo_default::tests::reason::reason;
use std::convert::Into;

#[test]
fn validate_dimension_first() {
    let mut d = ModelDescriptor::e5_small_repo_default(DType::F32);
    d.dimension = 0;
    d.max_seq_len = 0;
    d.query_prefix = "query:".into();
    assert!(reason(&d).contains("dimension"));
}
