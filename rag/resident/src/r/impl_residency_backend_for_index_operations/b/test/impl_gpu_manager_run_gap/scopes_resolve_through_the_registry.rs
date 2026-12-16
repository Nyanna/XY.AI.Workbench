use crate::c::entry_set::EntrySet;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::c::resolve_error::ResolveError;
use crate::a::stamp::Stamp;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;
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
