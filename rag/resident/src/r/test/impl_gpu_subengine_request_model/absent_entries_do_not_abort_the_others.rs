use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::index_rig::IndexRig;
use crate::b::index_spec::IndexSpec;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::entries_subengine::entriesSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::index_rig_fn::index_rig;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::index_spec_subengine::index_specSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::put_subengine::putSubengine;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn absent_entries_do_not_abort_the_others() {
    let rig = index_rig();
    rig.sub.activate().unwrap();
    rig.sub
        .attach_index(rig.id.clone(), Arc::clone(&rig.manager), index_specSubengine())
        .unwrap();
    putSubengine(&rig, &[1, 2]);
    let report = rig.sub.ensure_entries(&rig.id, &entriesSubengine(&[1, 9, 2])).unwrap();
    assert_eq!(report.loaded, entriesSubengine(& [1, 2]));
    assert_eq!(report.absent_in_index, entriesSubengine(& [9]));
}
