use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::raw_file::raw_file;
use std::ops::Fn;
use std::option::Option::None;
use std::result::Result::Err;
use crate::a::projection_error::ProjectionError::Load;

#[test]
fn structural_errors_are_load_errors() {
    let l = layerProjection("proj.weight");
    let load = |bytes: &[u8]| match Projection::from_bytes(bytes, &l, 3, 2) {
        Err(Load { path: None, .. }) => true,
        _ => false,
    };
    assert!(load(& []));
    assert!(load(& [1, 2, 3, 4, 5, 6, 7]));
    assert!(load(& u64::MAX.to_le_bytes()));
    assert!(load(& 1000u64.to_le_bytes()));
    assert!(load(& raw_file("not json", & [])));
    assert!(load(& raw_file("[1,2]", & [])));
    let entry = |offsets: &str| {
        raw_file(
            &format!(
                r#"{{"proj.weight":{{"dtype":"F32","shape":[2,3],"data_offsets":{offsets}}}}}"#
            ),
            &[0u8; 24],
        )
    };
    assert!(load(& entry("[24,0]")));
    assert!(load(& entry("[0,48]")));
    assert!(load(& entry("[0,20]")));
    assert!(load(& entry("[0,28]")));
    assert!(load(& entry("[0]")));
    assert!(load(& entry("[-1,5]")));
    assert!(Projection::from_bytes(& entry("[0,24]"), & l, 3, 2).is_ok());
    assert!(load(& raw_file(r#"{"proj.weight":{"dtype":"F32"}}"#, & [])));
    assert!(load(& raw_file(r#"{"proj.weight":5}"#, & [])));
}
