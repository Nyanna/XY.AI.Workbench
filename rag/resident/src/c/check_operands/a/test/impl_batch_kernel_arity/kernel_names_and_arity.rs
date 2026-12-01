use crate::a::batch_kernel::BatchKernel;

#[test]
fn kernel_names_and_arity() {
    assert_eq!(BatchKernel::MatMul.name(), "matmul");
    assert_eq!(BatchKernel::Add.name(), "add");
    assert_eq!(BatchKernel::Mul.name(), "mul");
    assert_eq!(BatchKernel::SoftmaxLastDim.name(), "softmax_last_dim");
    assert_eq!(BatchKernel::MatMul.arity(), 2);
    assert_eq!(BatchKernel::Add.arity(), 2);
    assert_eq!(BatchKernel::Mul.arity(), 2);
    assert_eq!(BatchKernel::SoftmaxLastDim.arity(), 1);
}
