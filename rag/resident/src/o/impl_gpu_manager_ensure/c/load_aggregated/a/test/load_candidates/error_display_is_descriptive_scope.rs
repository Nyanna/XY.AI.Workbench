use crate::b::index_error::IndexError;
use crate::c::resolve_error::ResolveError;
use crate::a::scope_kind::ScopeKind;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::unsupported_err::unsupported_err;
use std::string::ToString;

#[test]
fn error_display_is_descriptiveScope() {
    assert!(unsupported_err("prefix").to_string().contains("prefix"));
    assert!(! ResolveError::IndexUnavailable.to_string().is_empty());
    assert!(
        ResolveError::DuplicateResolver { kind : ScopeKind::Range } .to_string()
        .contains("range")
    );
    assert!(
        ResolveError::Index(IndexError::NotFound).to_string().contains(&
        IndexError::NotFound.to_string())
    );
}
