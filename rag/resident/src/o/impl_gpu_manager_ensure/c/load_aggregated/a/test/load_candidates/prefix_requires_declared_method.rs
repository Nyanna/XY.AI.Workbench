use crate::a::access_method::AccessMethod;
use crate::c::entry_set::EntrySet;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::unsupported_err::unsupported_err;
use std::default::Default;
use std::option::Option::None;
use std::result::Result::Err;
use crate::a::access_method::AccessMethod::Range;
use crate::d::scope::Scope::Prefix;

#[test]
fn prefix_requires_declared_method() {
    let index = FakeIndexScope::new(&[Range]);
    let out = ScopeResolverRegistry::default()
        .resolve(&Prefix { bytes: vec![1] }, &ctx(&index, None));
    assert_eq!(out, Err(unsupported_err("prefix")));
}
