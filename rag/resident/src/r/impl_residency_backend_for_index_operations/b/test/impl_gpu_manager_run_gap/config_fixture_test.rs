use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::dim_fixture::DIMFixture;
use crate::a::d_type_d::DTypeD;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::max_tokens_fixture::MAX_TOKENSFixture;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::segment_bytes_fixture::SEGMENT_BYTESFixture;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;

pub(crate) fn configFixtureTest() -> GpuManagerConfig {
    GpuManagerConfig {
        class: SlotClass::custom(MAX_TOKENSFixture).unwrap(),
        dim: DIMFixture,
        dtype: DTypeD::F32,
        segment_bytes: SEGMENT_BYTESFixture,
    }
}
