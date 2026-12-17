use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::hidden_encoder::HIDDENEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::out::OUT;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::rng_encoder::RngEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::safetensors_bytes::safetensors_bytes;
use std::iter::Iterator;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn projection() -> Arc<Projection> {
    let mut rng = RngEncoder(7);
    let w: Vec<f32> = (0..OUT * HIDDENEncoder).map(|_| rng.next()).collect();
    let bytes = safetensors_bytes(&[("proj.weight".to_string(), vec![OUT, HIDDENEncoder], w)]);
    let layer = ProjectionLayer {
        tensor_name: "proj.weight".to_string(),
    };
    Arc::new(Projection::from_bytes(&bytes, &layer, HIDDENEncoder, OUT).unwrap())
}
