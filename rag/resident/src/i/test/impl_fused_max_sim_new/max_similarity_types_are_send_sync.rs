use crate::i::impl_fused_max_sim_new::tests::exec::Exec;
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
