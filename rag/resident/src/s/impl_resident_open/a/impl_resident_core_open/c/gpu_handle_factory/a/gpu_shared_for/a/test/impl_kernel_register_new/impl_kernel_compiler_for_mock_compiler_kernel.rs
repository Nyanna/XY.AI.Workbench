use crate::b::code_image::CodeImage;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel::MockCompilerKernel;
use std::clone::Clone;
use std::ops::Fn;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl KernelCompiler for MockCompilerKernel {
    fn compile(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        self.calls.fetch_add(1, SeqCst);
        self.requests.lock().unwrap().push(req.clone());
        (self.f)(req)
    }
}
