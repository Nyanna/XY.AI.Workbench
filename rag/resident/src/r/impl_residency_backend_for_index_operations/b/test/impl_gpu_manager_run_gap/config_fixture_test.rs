#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::dim_fixture::DIMFixture;
use crate::a::d_type::DType;
use crate::b::gpu_manager_config::GpuManagerConfig;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::max_tokens_fixture::MAX_TOKENSFixture;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::segment_bytes_fixture::SEGMENT_BYTESFixture;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;

pub(crate) fn configFixtureTest() -> GpuManagerConfig {
    GpuManagerConfig {
        class: SlotClass::custom(MAX_TOKENSFixture).unwrap(),
        dim: DIMFixture,
        dtype: DType::F32,
        segment_bytes: SEGMENT_BYTESFixture,
    }
}
