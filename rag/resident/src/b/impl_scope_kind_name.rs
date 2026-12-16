use crate::a::scope_kind::ScopeKind::All;
use crate::a::scope_kind::ScopeKind::Centroid;
use crate::a::scope_kind::ScopeKind::Prefix;
use crate::a::scope_kind::ScopeKind::Range;
use crate::a::scope_kind::ScopeKind::Set;
use crate::a::scope_kind::ScopeKind::Subtree;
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
