#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_transformer::HIDDENTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::intermediate_transformer::INTERMEDIATETransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::layers_transformer::LAYERSTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::max_pos_transformer::MAX_POSTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::vocab_transformer::VOCABTransformer;
use std::ops::Fn;
use std::string::String;
use std::vec::Vec;

pub(crate) fn tensor_shapesTransformer(prefix: &str) -> Vec<(String, Vec<usize>)> {
    let p = |s: &str| format!("{prefix}{s}");
    let mut v = vec![
        (p("embeddings.word_embeddings.weight"), vec![VOCABTransformer, HIDDENTransformer]),
        (p("embeddings.position_embeddings.weight"), vec![MAX_POSTransformer, HIDDENTransformer]),
        (p("embeddings.token_type_embeddings.weight"), vec![2, HIDDENTransformer]),
        (p("embeddings.LayerNorm.weight"), vec![HIDDENTransformer]),
        (p("embeddings.LayerNorm.bias"), vec![HIDDENTransformer]),
    ];
    for i in 0..LAYERSTransformer {
        let dense = [
            ("attention.self.query", HIDDENTransformer, HIDDENTransformer),
            ("attention.self.key", HIDDENTransformer, HIDDENTransformer),
            ("attention.self.value", HIDDENTransformer, HIDDENTransformer),
            ("attention.output.dense", HIDDENTransformer, HIDDENTransformer),
            ("intermediate.dense", INTERMEDIATETransformer, HIDDENTransformer),
            ("output.dense", HIDDENTransformer, INTERMEDIATETransformer),
        ];
        for (part, out, inp) in dense {
            v.push((p(&format!("encoder.layer.{i}.{part}.weight")), vec![out, inp]));
            v.push((p(&format!("encoder.layer.{i}.{part}.bias")), vec![out]));
        }
        for part in ["attention.output.LayerNorm", "output.LayerNorm"] {
            v.push((p(&format!("encoder.layer.{i}.{part}.weight")), vec![HIDDENTransformer]));
            v.push((p(&format!("encoder.layer.{i}.{part}.bias")), vec![HIDDENTransformer]));
        }
    }
    v
}
