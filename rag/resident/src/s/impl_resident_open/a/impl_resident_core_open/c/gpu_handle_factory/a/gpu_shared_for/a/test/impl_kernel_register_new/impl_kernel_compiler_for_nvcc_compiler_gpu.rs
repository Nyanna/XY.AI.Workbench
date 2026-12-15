use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::nvcc_compiler_gpu::NvccCompilerGpu;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use crate::a::code_kind::CodeKind::Cubin;
use crate::a::code_kind::CodeKind::Ptx;
use crate::a::compiler_error::CompilerError::Failed;
use crate::a::compiler_error::CompilerError::Unavailable;
use std::fs::read;
use std::fs::write;
use std::io::Error;
use std::process::Command;

impl KernelCompiler for NvccCompilerGpu {
    fn compile(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError> {
            let unavailable = |e: Error| Unavailable(
                e.to_string(),
            );
            let src = self.dir.join(&req.file_name);
            let ext = match req.kind {
                Ptx => "ptx",
                Cubin => "cubin",
            };
            let out = self.dir.join(format!("{}.{ext}", req.file_name));
            write(&src, &req.source).map_err(unavailable)?;
            let mut cmd = Command::new(&self.nvcc);
            match req.kind {
                Ptx => {
                    cmd.arg("-ptx")
                        .arg(
                            format!("-arch={}", req.arch.replacen("sm_", "compute_", 1)),
                        );
                }
                Cubin => {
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
                return Err(Failed {
                    log: String::from_utf8_lossy(&output.stderr).into_owned(),
                });
            }
            let bytes = read(&out).map_err(unavailable)?;
            Ok(CodeImage { kind: req.kind, bytes })
        }
}
