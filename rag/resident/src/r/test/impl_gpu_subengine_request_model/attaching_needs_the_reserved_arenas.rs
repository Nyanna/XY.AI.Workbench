use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::index_rig::IndexRig;
use crate::b::index_spec::IndexSpec;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::index_rig_fn::index_rig;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::index_spec_subengine::index_specSubengine;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn attaching_needs_the_reserved_arenas() {
    let rig = index_rig();
    let err = rig
        .sub
        .attach_index(rig.id.clone(), Arc::clone(&rig.manager), index_specSubengine())
        .err()
        .unwrap();
    assert!(matches!(err, GpuError::InvalidConfig(_)), "{err:?}");
    assert!(rig.sub.index_memory(& rig.id).is_none());
}
