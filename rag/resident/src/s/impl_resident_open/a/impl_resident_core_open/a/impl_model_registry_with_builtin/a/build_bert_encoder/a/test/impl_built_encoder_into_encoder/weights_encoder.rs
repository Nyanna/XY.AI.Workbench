#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::rng_encoder_build::RngEncoderBuild;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::tensor_shapes_encoder_build::tensor_shapesEncoderBuild;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Extend;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn weightsEncoder(
    omit: Option<&str>,
    extra: &[(&str, Vec<usize>)],
) -> Vec<(String, Vec<usize>, Vec<f32>)> {
    let mut rng = RngEncoderBuild(42);
    let mut shapes = tensor_shapesEncoderBuild();
    shapes.extend(extra.iter().map(|(n, s)| (n.to_string(), s.clone())));
    shapes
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
