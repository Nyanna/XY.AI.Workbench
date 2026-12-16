use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::heads_encoder_build::HEADSEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::intermediate_encoder_build::INTERMEDIATEEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::layers_encoder_build::LAYERSEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::max_pos_encoder_build::MAX_POSEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::vocab_encoder_build::VOCABEncoderBuild;
use serde_json::Value;
use serde_json::json;

pub(crate) fn config_jsonEncoder() -> Value {
    json!(
        { "model_type" : "bert", "hidden_size" : HIDDENEncoderBuild, "num_hidden_layers" : LAYERSEncoderBuild,
        "num_attention_heads" : HEADSEncoderBuild, "intermediate_size" : INTERMEDIATEEncoderBuild, "vocab_size" :
        VOCABEncoderBuild, "max_position_embeddings" : MAX_POSEncoderBuild, "hidden_act" : "gelu",
        "layer_norm_eps" : 1e-12, "type_vocab_size" : 2 }
    )
}
