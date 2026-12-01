use crate::c::entry_set::EntrySet;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn thread_safety() {
    fn check<T: Send + Sync + 'static>() {}
    check::<Scope>();
    check::<ScopeKind>();
    check::<EntrySet>();
}
