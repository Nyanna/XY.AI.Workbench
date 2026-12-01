use crate::a::d_type::DType;
use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixed_index::FixedIndex;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::h::loaded_queue::LoadedQueue;
use crate::d::reference_index::ReferenceIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::build_fixture::buildFixture;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::reference_index_fn::reference_index;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;
use std::sync::Arc;

#[test]
fn index_dtype_must_match_the_configuration() {
    let index = reference_index(DType::F16);
    let (_services, _queue, manager) = buildFixture(
        Arc::new(FixedIndex(index as Arc<dyn Index>)),
    );
    let err = manager.ensure(&set(&[1])).unwrap_err();
    assert_eq!(
        err, GpuManagerError::DTypeMismatch { index : DType::F16, configured : DType::F32
        }
    );
}
