#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::dim_fixture::DIMFixture;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::max_tokens_fixture::MAX_TOKENSFixture;

pub(crate) const SLOT_BYTESFixture: u64 = (MAX_TOKENSFixture * DIMFixture * 4) as u64;
