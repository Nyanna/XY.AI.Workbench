use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::resolution_hit::ResolutionHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use crate::f::segment_binding::SegmentBinding;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn hit_resolution_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<SegmentBinding>();
    check::<HitLocation>();
    check::<ResolvedHit>();
    check::<HitResolveError>();
    check::<ResolutionHit>();
}
