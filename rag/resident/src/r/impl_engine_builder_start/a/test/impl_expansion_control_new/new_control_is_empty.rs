use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::a::resource_kind::ResourceKind;

#[test]
fn new_control_is_empty() {
    let control = ExpansionControl::new();
    assert!(! control.has_idle());
    assert!(control.snapshot().is_empty());
    assert!(control.underserved().is_empty());
    assert!(control.notifications(ResourceKind::Tokenizer).is_empty());
}
