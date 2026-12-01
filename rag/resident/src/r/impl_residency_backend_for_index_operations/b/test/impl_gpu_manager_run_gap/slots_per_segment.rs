#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::segment_bytes_fixture::SEGMENT_BYTESFixture;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::slot_bytes_fixture::SLOT_BYTESFixture;

pub(crate) const SLOTS_PER_SEGMENT: u32 = (SEGMENT_BYTESFixture / SLOT_BYTESFixture) as u32;
