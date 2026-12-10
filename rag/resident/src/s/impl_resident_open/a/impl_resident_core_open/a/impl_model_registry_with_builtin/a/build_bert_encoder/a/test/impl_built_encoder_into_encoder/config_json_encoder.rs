#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::heads_encoder_build::HEADSEncoderBuild;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::hidden_encoder_build::HIDDENEncoderBuild;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::intermediate_encoder_build::INTERMEDIATEEncoderBuild;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::layers_encoder_build::LAYERSEncoderBuild;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::max_pos_encoder_build::MAX_POSEncoderBuild;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::vocab_encoder_build::VOCABEncoderBuild;
use serde_json::json;

pub(crate) fn config_jsonEncoder() -> serde_json::Value {
    json!(
        { "model_type" : "bert", "hidden_size" : HIDDENEncoderBuild, "num_hidden_layers" : LAYERSEncoderBuild,
        "num_attention_heads" : HEADSEncoderBuild, "intermediate_size" : INTERMEDIATEEncoderBuild, "vocab_size" :
        VOCABEncoderBuild, "max_position_embeddings" : MAX_POSEncoderBuild, "hidden_act" : "gelu",
        "layer_norm_eps" : 1e-12, "type_vocab_size" : 2 }
    )
}
