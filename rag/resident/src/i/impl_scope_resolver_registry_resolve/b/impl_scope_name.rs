use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;

impl Scope {
    pub(crate) fn name(&self) -> &'static str {
        self.kind().name()
    }
}

#[cfg(test)]
#[path = "test/impl_scope_name.rs"]
mod tests;
