use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::heads_model::HEADSModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::hidden_model::HIDDENModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::intermediate_model::INTERMEDIATEModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::layers_model::LAYERSModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::max_pos_model::MAX_POSModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::vocab_model::VOCABModel;
use serde_json::Value;
use serde_json::json;

pub(crate) fn config_jsonModel() -> Value {
    json!(
        { "model_type" : "bert", "hidden_size" : HIDDENModel, "num_hidden_layers" : LAYERSModel,
        "num_attention_heads" : HEADSModel, "intermediate_size" : INTERMEDIATEModel, "vocab_size" :
        VOCABModel, "max_position_embeddings" : MAX_POSModel, "hidden_act" : "gelu",
        "layer_norm_eps" : 1e-12, "type_vocab_size" : 2 }
    )
}
