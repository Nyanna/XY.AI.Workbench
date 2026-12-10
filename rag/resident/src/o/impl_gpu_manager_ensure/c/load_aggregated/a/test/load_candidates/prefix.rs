use crate::a::access_method::AccessMethod;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
use std::default::Default;
use std::option::Option::None;

pub(crate) fn prefix(bytes: &[u8]) -> EntrySet {
    let index = FakeIndexScope::new(&[AccessMethod::Prefix]);
    let out = ScopeResolverRegistry::default()
        .resolve(
            &Scope::Prefix {
                bytes: bytes.to_vec(),
            },
            &ctx(&index, None),
        )
        .unwrap();
    assert_eq!(index.touches(), 0);
    out
}
