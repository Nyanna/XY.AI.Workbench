use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::tensor_spec::TensorSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::safetensors::safetensors;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::spec_projection::specProjection;
use std::convert::Into;
use std::string::ToString;

#[test]
fn unsupported_weight_dtype() {
    for dtype in ["I64", "F64", "U8"] {
        let bytes = safetensors(&[specProjection("proj.weight", dtype, &[2, 3], vec![0; 6])]);
        let err = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 3, 2)
            .unwrap_err();
        assert_eq!(
            err, ProjectionError::IncompatibleDType { tensor : "proj.weight".into(),
            dtype : dtype.into() }
        );
    }
    let err = ProjectionError::IncompatibleDType {
        tensor: "t".into(),
        dtype: "I64".into(),
    };
    assert_eq!(
        err.to_string(), "inkompatibel: Tensor t hat nicht unterstützten Typ I64"
    );
}
