use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::heads_encoder::HEADSEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::hidden_encoder::HIDDENEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::intermediate_encoder::INTERMEDIATEEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::layers_encoder::LAYERSEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::max_pos_encoder::MAX_POSEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::rng_encoder::RngEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::vocab_encoder::VOCABEncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::safetensors_bytes::safetensors_bytes;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::tensor_shapes_encoder::tensor_shapesEncoder;
use serde_json::json;
use std::fs::write;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::path::Path;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn write_modelEncoder(dir: &Path) {
    let mut rng = RngEncoder(42);
    let weights: Vec<_> = tensor_shapesEncoder()
        .into_iter()
        .map(|(name, shape)| {
            let n: usize = shape.iter().product();
            let ln_weight = name.contains("LayerNorm") && name.ends_with(".weight");
            let values = (0..n)
                .map(|_| if ln_weight { 1.0 + rng.next() * 0.1 } else { rng.next() })
                .collect();
            (name, shape, values)
        })
        .collect();
    let config = json!(
        { "model_type" : "bert", "hidden_size" : HIDDENEncoder, "num_hidden_layers" : LAYERSEncoder,
        "num_attention_heads" : HEADSEncoder, "intermediate_size" : INTERMEDIATEEncoder, "vocab_size" :
        VOCABEncoder, "max_position_embeddings" : MAX_POSEncoder, "hidden_act" : "gelu",
        "layer_norm_eps" : 1e-12, "type_vocab_size" : 2 }
    );
    write(dir.join("config.json"), config.to_string()).unwrap();
    write(dir.join("model.safetensors"), safetensors_bytes(&weights)).unwrap();
}
