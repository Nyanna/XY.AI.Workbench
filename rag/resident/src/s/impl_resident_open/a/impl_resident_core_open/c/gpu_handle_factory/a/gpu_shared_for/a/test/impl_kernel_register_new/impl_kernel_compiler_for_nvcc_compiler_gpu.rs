use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::nvcc_compiler_gpu::NvccCompilerGpu;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl KernelCompiler for NvccCompilerGpu {
    fn compile(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError> {
            let unavailable = |e: std::io::Error| CompilerError::Unavailable(
                e.to_string(),
            );
            let src = self.dir.join(&req.file_name);
            let ext = match req.kind {
                CodeKind::Ptx => "ptx",
                CodeKind::Cubin => "cubin",
            };
            let out = self.dir.join(format!("{}.{ext}", req.file_name));
            std::fs::write(&src, &req.source).map_err(unavailable)?;
            let mut cmd = std::process::Command::new(&self.nvcc);
            match req.kind {
                CodeKind::Ptx => {
                    cmd.arg("-ptx")
                        .arg(
                            format!("-arch={}", req.arch.replacen("sm_", "compute_", 1)),
                        );
                }
                CodeKind::Cubin => {
                    cmd.arg("-cubin").arg(format!("-arch={}", req.arch));
                }
            }
            let output = cmd
                .arg("-o")
                .arg(&out)
                .arg(&src)
                .output()
                .map_err(unavailable)?;
            if !output.status.success() {
                return Err(CompilerError::Failed {
                    log: String::from_utf8_lossy(&output.stderr).into_owned(),
                });
            }
            let bytes = std::fs::read(&out).map_err(unavailable)?;
            Ok(CodeImage { kind: req.kind, bytes })
        }
}
