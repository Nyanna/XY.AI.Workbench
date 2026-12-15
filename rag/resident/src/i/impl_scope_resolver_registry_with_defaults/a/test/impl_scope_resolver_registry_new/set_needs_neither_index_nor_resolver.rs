use crate::c::entry_set::EntrySet;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::clone::Clone;
use std::default::Default;
use crate::d::scope::Scope::Set;

#[test]
fn set_needs_neither_index_nor_resolver() {
    let registry = ScopeResolverRegistry::new();
    let set = EntrySet::from_ids([4, 8, u64::MAX]);
    let out = registry
        .resolve(&Set(set.clone()), &ResolveContext::default())
        .unwrap();
    assert_eq!(out, set);
}
