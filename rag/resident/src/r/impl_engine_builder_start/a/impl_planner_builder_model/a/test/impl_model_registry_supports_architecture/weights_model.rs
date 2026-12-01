#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::rng_model::RngModel;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::tensor_shapes_model::tensor_shapesModel;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;

pub(crate) fn weightsModel() -> Vec<(String, Vec<usize>, Vec<f32>)> {
    let mut rng = RngModel(42);
    tensor_shapesModel()
        .into_iter()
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
