use crate::a::ensure_summary::EnsureSummary;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops_fn::rigIndexOps;

#[test]
fn backend_ensure_reports_the_list_lengths() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    let first = ResidencyBackend::ensure(&r.ops, &r.scope(&[1, 2, 3, 99])).unwrap();
    assert_eq!(
        first, EnsureSummary { loaded : 3, already_resident : 0, missing : 1, failed : 0
        }
    );
    let second = ResidencyBackend::ensure(&r.ops, &r.scope(&[1, 2, 3, 99])).unwrap();
    assert_eq!(
        second, EnsureSummary { loaded : 0, already_resident : 3, missing : 1, failed : 0
        }
    );
    assert!(r.queue.is_empty());
}
