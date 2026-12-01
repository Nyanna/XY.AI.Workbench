use crate::a::prefix_resolver::PrefixResolver;
use crate::a::range_resolver::RangeResolver;
use crate::c::resolve_error::ResolveError;
use crate::a::scope_kind::ScopeKind;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn register_accepts_each_kind_once_on_empty_registry() {
    let mut registry = ScopeResolverRegistry::new();
    registry.register(Arc::new(PrefixResolver)).unwrap();
    assert_eq!(
        registry.register(Arc::new(PrefixResolver)), Err(ResolveError::DuplicateResolver
        { kind : ScopeKind::Prefix })
    );
    registry.register(Arc::new(RangeResolver)).unwrap();
}
