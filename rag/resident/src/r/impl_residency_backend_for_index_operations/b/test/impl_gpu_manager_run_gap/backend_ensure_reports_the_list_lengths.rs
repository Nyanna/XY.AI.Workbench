use crate::a::ensure_summary::EnsureSummary;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;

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
