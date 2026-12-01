use crate::a::access_method::AccessMethod;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::unsupported_err::unsupported_err;
use std::default::Default;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn range_requires_declared_method() {
    let index = FakeIndexScope::new(&[AccessMethod::Prefix]);
    let out = ScopeResolverRegistry::default()
        .resolve(&Scope::Range { start: 0, end: 4 }, &ctx(&index, None));
    assert_eq!(out, Err(unsupported_err("range")));
}
