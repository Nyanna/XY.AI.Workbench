#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::heads_model::HEADSModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::hidden_model::HIDDENModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::intermediate_model::INTERMEDIATEModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::layers_model::LAYERSModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::max_pos_model::MAX_POSModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::vocab_model::VOCABModel;
use serde_json::json;

pub(crate) fn config_jsonModel() -> serde_json::Value {
    json!(
        { "model_type" : "bert", "hidden_size" : HIDDENModel, "num_hidden_layers" : LAYERSModel,
        "num_attention_heads" : HEADSModel, "intermediate_size" : INTERMEDIATEModel, "vocab_size" :
        VOCABModel, "max_position_embeddings" : MAX_POSModel, "hidden_act" : "gelu",
        "layer_norm_eps" : 1e-12, "type_vocab_size" : 2 }
    )
}
