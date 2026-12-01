use crate::b::code_image::CodeImage;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::mock_compiler_kernel::MockCompilerKernel;
use std::clone::Clone;
use std::ops::Fn;
use std::result::Result;
use std::sync::atomic::Ordering;

impl KernelCompiler for MockCompilerKernel {
    fn compile(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.requests.lock().unwrap().push(req.clone());
        (self.f)(req)
    }
}
