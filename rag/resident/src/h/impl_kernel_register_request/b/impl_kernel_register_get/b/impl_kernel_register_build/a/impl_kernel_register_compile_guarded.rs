use crate::a::compiler_error::CompilerError::Failed;
use crate::b::code_image::CodeImage;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::g::kernel_register::KernelRegister;
use crate::a::panic_payload_text::panic_payload_text;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result;

impl KernelRegister {
    pub(crate) fn compile_guarded(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        catch_unwind(AssertUnwindSafe(|| self.compiler.compile(req)))
            .unwrap_or_else(|p| {
                Err(Failed {
                    log: format!(
                        "compiler panicked: {}", panic_payload_text(&* p)
                        .unwrap_or("panic with non-text payload")
                    ),
                })
            })
    }
}
