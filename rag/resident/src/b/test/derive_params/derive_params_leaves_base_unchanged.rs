use crate::a::task_params::TaskParams;
use crate::b::derive_params::derive_params;

#[test]
fn derive_params_leaves_base_unchanged() {
    let base = TaskParams { priority: 1 };
    let derived = derive_params(&base, |p| p.priority = 5);
    assert_eq!(base.priority, 1);
    assert_eq!(derived.priority, 5);
}
