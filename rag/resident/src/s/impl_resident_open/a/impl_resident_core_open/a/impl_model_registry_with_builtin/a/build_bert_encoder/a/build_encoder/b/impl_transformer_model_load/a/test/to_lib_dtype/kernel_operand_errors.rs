use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_f32::cpu_f32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_u32::cpu_u32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::run_library::runLibrary;
use candle_core::Device;
use candle_core::Tensor;
use std::clone::Clone;
use std::result::Result::Err;

#[test]
fn kernel_operand_errors() {
    let a = cpu_f32(vec![1.0; 4], &[2, 2]);
    let v = cpu_f32(vec![1.0; 3], &[3]);
    let u = cpu_u32(vec![1; 4], &[2, 2]);
    for name in ["matmul", "add", "mul", "softmax_last_dim"] {
        assert!(
            matches!(runLibrary(name, & []), Err(AdapterError::Mismatch(_))), "{name} arity"
        );
        assert!(
            matches!(runLibrary(name, & [a.clone(), a.clone(), a.clone()]),
            Err(AdapterError::Mismatch(_))), "{name} arity"
        );
    }
    assert!(matches!(runLibrary("add", & [a.clone()]), Err(AdapterError::Mismatch(_))));
    assert!(
        matches!(runLibrary("softmax_last_dim", & [a.clone(), a.clone()]),
        Err(AdapterError::Mismatch(_)))
    );
    assert!(
        matches!(runLibrary("add", & [a.clone(), v.clone()]), Err(AdapterError::Mismatch(_)))
    );
    assert!(
        matches!(runLibrary("mul", & [a.clone(), u.clone()]), Err(AdapterError::Mismatch(_)))
    );
    assert!(
        matches!(runLibrary("matmul", & [a.clone(), v.clone()]), Err(AdapterError::Mismatch(_)))
    );
    assert!(
        matches!(runLibrary("matmul", & [u.clone(), u.clone()]), Err(AdapterError::Mismatch(_)))
    );
    let wide = cpu_f32(vec![1.0; 6], &[3, 2]);
    assert!(
        matches!(runLibrary("matmul", & [a.clone(), wide]), Err(AdapterError::Mismatch(_)))
    );
    assert!(matches!(runLibrary("softmax_last_dim", & [u]), Err(AdapterError::Mismatch(_))));
    let scalar = LibTensor::from_lib(Tensor::new(1f32, &Device::Cpu).unwrap());
    assert!(
        matches!(runLibrary("softmax_last_dim", & [scalar]), Err(AdapterError::Mismatch(_)))
    );
    let f64t = LibTensor::from_lib(Tensor::new(&[1f64, 2.0], &Device::Cpu).unwrap());
    assert!(
        matches!(runLibrary("add", & [f64t.clone(), f64t]), Err(AdapterError::Mismatch(_)))
    );
}
