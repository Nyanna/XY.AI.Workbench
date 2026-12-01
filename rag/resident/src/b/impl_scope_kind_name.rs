use crate::a::scope_kind::ScopeKind;

impl ScopeKind {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            ScopeKind::All => "all",
            ScopeKind::Range => "range",
            ScopeKind::Set => "set",
            ScopeKind::Subtree => "subtree",
            ScopeKind::Prefix => "prefix",
            ScopeKind::Centroid => "centroid",
        }
    }
}
