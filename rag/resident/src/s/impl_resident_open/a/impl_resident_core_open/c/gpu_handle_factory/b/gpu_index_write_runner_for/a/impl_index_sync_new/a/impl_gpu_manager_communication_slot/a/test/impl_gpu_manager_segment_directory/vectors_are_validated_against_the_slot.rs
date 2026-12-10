#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::max_tokens_fixture::MAX_TOKENSFixture;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn vectors_are_validated_against_the_slot() {
    let f = FixtureFixture::new();
    let inner = &f.manager.inner;
    assert_eq!(inner.validate_vector(0), Ok(0));
    assert_eq!(inner.validate_vector(16), Ok(1));
    assert_eq!(inner.validate_vector(32), Ok(2));
    assert_eq!(
        inner.validate_vector(15), Err(GpuManagerError::InvalidVector { len : 15,
        row_bytes : 16 })
    );
    assert_eq!(
        inner.validate_vector(48), Err(GpuManagerError::TooManyTokens { tokens : 3, max :
        MAX_TOKENSFixture
        })
    );
}
