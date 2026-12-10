#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::exec::Exec;
use crate::h::fused_max_sim::FusedMaxSim;
use crate::c::max_sim_error::MaxSimError;
use crate::c::tiled_max_sim::TiledMaxSim;
use crate::f::top_k_request::TopKRequest;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn max_similarity_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<TiledMaxSim>();
    check::<FusedMaxSim<Exec>>();
    check::<MaxSimError>();
    check::<TopKRequest<'static>>();
}
