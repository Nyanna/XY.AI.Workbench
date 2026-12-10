#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::dim_fixture::DIMFixture;
use crate::a::d_type::DType;
use crate::b::gpu_manager_config::GpuManagerConfig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::max_tokens_fixture::MAX_TOKENSFixture;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::segment_bytes_fixture::SEGMENT_BYTESFixture;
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
