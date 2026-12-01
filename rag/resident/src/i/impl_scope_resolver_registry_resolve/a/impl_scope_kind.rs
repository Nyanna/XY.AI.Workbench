use crate::c::entry_set::EntrySet;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;

impl Scope {
    pub(crate) fn kind(&self) -> ScopeKind {
        match self {
            Scope::All => ScopeKind::All,
            Scope::Range { .. } => ScopeKind::Range,
            Scope::Set(_) => ScopeKind::Set,
            Scope::Subtree { .. } => ScopeKind::Subtree,
            Scope::Prefix { .. } => ScopeKind::Prefix,
            Scope::Centroid { .. } => ScopeKind::Centroid,
        }
    }
}
