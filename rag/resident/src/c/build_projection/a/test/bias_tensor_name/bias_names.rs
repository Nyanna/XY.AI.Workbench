use crate::c::build_projection::a::bias_tensor_name::bias_tensor_name;

#[test]
fn bias_names() {
    assert_eq!(bias_tensor_name("proj.weight"), "proj.bias");
    assert_eq!(bias_tensor_name("weight"), "bias");
    assert_eq!(bias_tensor_name("proj"), "projbias");
    assert_eq!(bias_tensor_name(""), "bias");
    assert_eq!(bias_tensor_name("weight.weight"), "weight.bias");
}
