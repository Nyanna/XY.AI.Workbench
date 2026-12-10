use crate::a::access_method::AccessMethod;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::claims_kind::ClaimsKind;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ids::ids;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn custom_resolver_is_dispatched_after_registration() {
    let mut registry = ScopeResolverRegistry::new();
    registry.register(Arc::new(ClaimsKind(ScopeKind::Subtree))).unwrap();
    let index = FakeIndexScope::new(&[AccessMethod::Range]);
    let out = registry.resolve(&Scope::Subtree { root: 1 }, &ctx(&index, None)).unwrap();
    assert_eq!(ids(& out), vec![42]);
}
