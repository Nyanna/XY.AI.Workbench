use crate::a::projection::Projection;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::tensor_spec::TensorSpec;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::safetensors::safetensors;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::spec_projection::specProjection;
use crate::a::projection_error::ProjectionError::IncompatibleDType;
use std::convert::Into;
use std::string::ToString;

#[test]
fn unsupported_weight_dtype() {
    for dtype in ["I64", "F64", "U8"] {
        let bytes = safetensors(&[specProjection("proj.weight", dtype, &[2, 3], vec![0; 6])]);
        let err = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 3, 2)
            .unwrap_err();
        assert_eq!(
            err, IncompatibleDType { tensor : "proj.weight".into(),
            dtype : dtype.into() }
        );
    }
    let err = IncompatibleDType {
        tensor: "t".into(),
        dtype: "I64".into(),
    };
    assert_eq!(
        err.to_string(), "inkompatibel: Tensor t hat nicht unterstützten Typ I64"
    );
}
