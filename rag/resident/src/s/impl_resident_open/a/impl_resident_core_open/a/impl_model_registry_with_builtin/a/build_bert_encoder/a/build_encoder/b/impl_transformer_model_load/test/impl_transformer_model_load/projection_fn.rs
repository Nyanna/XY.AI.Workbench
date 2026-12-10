#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_encoder::HIDDENEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::out::OUT;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::rng_encoder::RngEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::safetensors_bytes::safetensors_bytes;
use std::iter::Iterator;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn projection() -> Arc<Projection> {
    let mut rng = RngEncoder(7);
    let w: Vec<f32> = (0..OUT * HIDDENEncoder).map(|_| rng.next()).collect();
    let bytes = safetensors_bytes(&[("proj.weight".to_string(), vec![OUT, HIDDENEncoder], w)]);
    let layer = ProjectionLayer {
        tensor_name: "proj.weight".to_string(),
    };
    Arc::new(Projection::from_bytes(&bytes, &layer, HIDDENEncoder, OUT).unwrap())
}
