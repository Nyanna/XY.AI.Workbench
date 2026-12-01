use crate::a::resource_kind::ResourceKind;
use crate::q::impl_gpu_subengine_build::a::default_kernel_names::default_kernel_names;
use std::option::Option::Some;
use std::string::String;

#[test]
fn default_kernel_names_map_the_scorer_only() {
    let names = default_kernel_names();
    assert_eq!(names.len(), 1);
    assert_eq!(names.get(&ResourceKind::Scorer).map(String::as_str), Some("score_dot"));
}
