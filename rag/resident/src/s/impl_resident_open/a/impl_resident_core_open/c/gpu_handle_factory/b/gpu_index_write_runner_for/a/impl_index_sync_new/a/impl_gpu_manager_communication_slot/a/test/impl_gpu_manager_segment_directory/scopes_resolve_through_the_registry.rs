use crate::c::entry_set::EntrySet;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::stamp::Stamp;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
use crate::d::scope::Scope::All;
use crate::d::scope::Scope::Range;
use crate::d::scope::Scope::Set;

#[test]
fn scopes_resolve_through_the_registry() {
    let f = FixtureFixture::new();
    f.put(1, 2, 1.0);
    f.put(2, 2, 2.0);
    let resolved = f.manager.resolve_scope(&Set(set(&[4, 5]))).unwrap();
    assert_eq!(resolved.len(), 2);
    let everything = f.manager.resolve_scope(&All).unwrap();
    assert_eq!(everything.len(), 2);
    let err = f.manager.resolve_scope(&Range { start: 1, end: 3 }).unwrap_err();
    assert!(matches!(err, GpuManagerError::Resolve(ResolveError::Unsupported { .. })));
}
