use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::claims_kind::ClaimsKind;
use crate::c::resolve_error::ResolveError;
use crate::a::scope_kind::ScopeKind;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::result::Result::Err;
use std::sync::Arc;
use crate::a::scope_kind::ScopeKind::All;
use crate::a::scope_kind::ScopeKind::Set;

#[test]
fn all_and_set_are_always_taken() {
    let mut registry = ScopeResolverRegistry::new();
    for kind in [All, Set] {
        assert_eq!(
            registry.register(Arc::new(ClaimsKind(kind))),
            Err(ResolveError::DuplicateResolver { kind })
        );
    }
}
