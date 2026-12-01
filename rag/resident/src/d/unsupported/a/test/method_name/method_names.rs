use crate::a::access_method::AccessMethod;
use crate::d::unsupported::a::method_name::method_name;

#[test]
fn method_names() {
    assert_eq!(method_name(AccessMethod::Centroid), "centroid");
    assert_eq!(method_name(AccessMethod::Prefix), "prefix");
    assert_eq!(method_name(AccessMethod::Subtree), "subtree");
    assert_eq!(method_name(AccessMethod::Range), "range");
}
