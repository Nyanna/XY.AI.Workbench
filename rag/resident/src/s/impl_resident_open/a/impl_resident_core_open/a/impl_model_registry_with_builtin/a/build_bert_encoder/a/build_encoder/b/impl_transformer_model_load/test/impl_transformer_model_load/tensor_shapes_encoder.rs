#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_encoder::HIDDENEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::intermediate_encoder::INTERMEDIATEEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::layers_encoder::LAYERSEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::max_pos_encoder::MAX_POSEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::vocab_encoder::VOCABEncoder;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn tensor_shapesEncoder() -> Vec<(String, Vec<usize>)> {
    let mut v = vec![
        ("embeddings.word_embeddings.weight".to_string(), vec![VOCABEncoder, HIDDENEncoder]),
        ("embeddings.position_embeddings.weight".to_string(), vec![MAX_POSEncoder, HIDDENEncoder]),
        ("embeddings.token_type_embeddings.weight".to_string(), vec![2, HIDDENEncoder]),
        ("embeddings.LayerNorm.weight".to_string(), vec![HIDDENEncoder]),
        ("embeddings.LayerNorm.bias".to_string(), vec![HIDDENEncoder]),
    ];
    for i in 0..LAYERSEncoder {
        let dense = [
            ("attention.self.query", HIDDENEncoder, HIDDENEncoder),
            ("attention.self.key", HIDDENEncoder, HIDDENEncoder),
            ("attention.self.value", HIDDENEncoder, HIDDENEncoder),
            ("attention.output.dense", HIDDENEncoder, HIDDENEncoder),
            ("intermediate.dense", INTERMEDIATEEncoder, HIDDENEncoder),
            ("output.dense", HIDDENEncoder, INTERMEDIATEEncoder),
        ];
        for (part, out, inp) in dense {
            v.push((format!("encoder.layer.{i}.{part}.weight"), vec![out, inp]));
            v.push((format!("encoder.layer.{i}.{part}.bias"), vec![out]));
        }
        for part in ["attention.output.LayerNorm", "output.LayerNorm"] {
            v.push((format!("encoder.layer.{i}.{part}.weight"), vec![HIDDENEncoder]));
            v.push((format!("encoder.layer.{i}.{part}.bias"), vec![HIDDENEncoder]));
        }
    }
    v
}
