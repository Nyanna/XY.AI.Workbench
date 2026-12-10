use crate::a::d_type::DType;
use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::e::impl_model_descriptor_e5_small_repo_default::impl_model_descriptor_e5_small_repo_default::tests::reason::reason;
use std::convert::Into;
use std::string::String;

#[test]
fn validate_prefixes() {
    let mut d = ModelDescriptor::e5_small_repo_default(DType::F32);
    d.query_prefix = "query:".into();
    d.passage_prefix = "passage:".into();
    let r = reason(&d);
    assert!(r.contains("query_prefix"));
    assert!(r.contains("\"query:\""));
    d.query_prefix = String::new();
    assert!(reason(&d).contains("passage_prefix"));
    d.passage_prefix = " ".into();
    assert!(d.validate().is_ok());
}
