use crate::c::entry_set::EntrySet;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::default::Default;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn non_set_scopes_require_index() {
    let registry = ScopeResolverRegistry::with_defaults();
    let scopes = [
        Scope::All,
        Scope::Range { start: 0, end: 5 },
        Scope::Subtree { root: 1 },
        Scope::Prefix { bytes: vec![1] },
        Scope::Centroid {
            count: 1,
            radius: None,
        },
    ];
    for scope in scopes {
        assert_eq!(
            registry.resolve(& scope, & ResolveContext::default()),
            Err(ResolveError::IndexUnavailable), "{scope:?}"
        );
    }
}
