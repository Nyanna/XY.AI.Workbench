use crate::a::d_type_d::DTypeD;
use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::multi_vector_config::MultiVectorConfig;
use std::option::Option::Some;
use std::string::String;

#[test]
fn multi_vector_not_validated() {
    let mut d = ModelDescriptor::e5_small_repo_default(DTypeD::F32);
    d.multi_vector = Some(MultiVectorConfig {
        max_query_len: 0,
        max_document_len: 0,
        query_marker: String::new(),
        document_marker: String::new(),
        dimension: 0,
        skiplist: vec![],
    });
    assert!(d.validate().is_ok());
}
