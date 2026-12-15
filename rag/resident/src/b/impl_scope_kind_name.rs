use crate::a::scope_kind::ScopeKind;

impl ScopeKind {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            All => "all",
            Range => "range",
            Set => "set",
            Subtree => "subtree",
            Prefix => "prefix",
            Centroid => "centroid",
        }
    }
}
