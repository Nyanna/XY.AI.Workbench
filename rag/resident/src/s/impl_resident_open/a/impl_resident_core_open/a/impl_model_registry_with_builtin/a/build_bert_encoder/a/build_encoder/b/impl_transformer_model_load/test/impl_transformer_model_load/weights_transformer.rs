#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::rng_transformer::RngTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::tensor_shapes_transformer::tensor_shapesTransformer;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::string::String;
use std::vec::Vec;

pub(crate) fn weightsTransformer(prefix: &str, omit: Option<&str>) -> Vec<(String, Vec<usize>, Vec<f32>)> {
    let mut rng = RngTransformer(42);
    tensor_shapesTransformer(prefix)
        .into_iter()
        .filter(|(name, _)| Some(name.as_str()) != omit)
        .map(|(name, shape)| {
            let n: usize = shape.iter().product();
            let ln_weight = name.contains("LayerNorm") && name.ends_with(".weight");
            let values = (0..n)
                .map(|_| if ln_weight { 1.0 + rng.next() * 0.1 } else { rng.next() })
                .collect();
            (name, shape, values)
        })
        .collect()
}
