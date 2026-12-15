use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::capturing_compiler::CapturingCompiler;
use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl KernelCompiler for CapturingCompiler {
    fn compile(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        self.calls.fetch_add(1, SeqCst);
        self.requests.lock().unwrap().push(req.clone());
        Ok(CodeImage {
            kind: req.kind,
            bytes: vec![1],
        })
    }
}
