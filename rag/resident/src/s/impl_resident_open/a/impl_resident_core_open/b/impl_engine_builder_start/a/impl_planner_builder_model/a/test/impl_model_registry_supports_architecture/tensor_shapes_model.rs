use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::hidden_model::HIDDENModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::intermediate_model::INTERMEDIATEModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::layers_model::LAYERSModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::max_pos_model::MAX_POSModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::vocab_model::VOCABModel;
use std::convert::Into;
use std::string::String;
use std::vec::Vec;

pub(crate) fn tensor_shapesModel() -> Vec<(String, Vec<usize>)> {
    let mut v: Vec<(String, Vec<usize>)> = vec![
        ("embeddings.word_embeddings.weight".into(), vec![VOCABModel, HIDDENModel]),
        ("embeddings.position_embeddings.weight".into(), vec![MAX_POSModel, HIDDENModel]),
        ("embeddings.token_type_embeddings.weight".into(), vec![2, HIDDENModel]),
        ("embeddings.LayerNorm.weight".into(), vec![HIDDENModel]),
        ("embeddings.LayerNorm.bias".into(), vec![HIDDENModel]),
    ];
    for i in 0..LAYERSModel {
        let dense = [
            ("attention.self.query", HIDDENModel, HIDDENModel),
            ("attention.self.key", HIDDENModel, HIDDENModel),
            ("attention.self.value", HIDDENModel, HIDDENModel),
            ("attention.output.dense", HIDDENModel, HIDDENModel),
            ("intermediate.dense", INTERMEDIATEModel, HIDDENModel),
            ("output.dense", HIDDENModel, INTERMEDIATEModel),
        ];
        for (part, out, inp) in dense {
            v.push((format!("encoder.layer.{i}.{part}.weight"), vec![out, inp]));
            v.push((format!("encoder.layer.{i}.{part}.bias"), vec![out]));
        }
        for part in ["attention.output.LayerNorm", "output.LayerNorm"] {
            v.push((format!("encoder.layer.{i}.{part}.weight"), vec![HIDDENModel]));
            v.push((format!("encoder.layer.{i}.{part}.bias"), vec![HIDDENModel]));
        }
    }
    v
}
