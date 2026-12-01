use crate::b::compile_request::CompileRequest;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_compiler_embedding::MockCompilerEmbedding;
use crate::a::variant::Variant;
use crate::a::write_kernel_name::WRITE_KERNEL_NAME;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding_fn::envEmbedding;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

pub(crate) fn captured_source(dim: u32) -> CompileRequest {
    let e = envEmbedding();
    e.register
        .request(
            WRITE_KERNEL_NAME,
            DType::F32,
            Variant {
                dim: Some(dim),
                tile: None,
            },
        )
        .unwrap();
    let req = e.compiler.requests.lock().unwrap()[0].clone();
    req
}
