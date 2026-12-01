use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::c::kernel_compiler::KernelCompiler;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use crate::a::scratch::Scratch;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::process::Command;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

impl KernelCompiler for NvccCompilerNvcc {
    fn compile(&self, req: &CompileRequest) -> Result<CodeImage, CompilerError> {
        let name = &req.file_name;
        if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
            return Err(CompilerError::Failed {
                log: format!("invalid source file name '{name}'"),
            });
        }
        let (mode, ext, arch) = match req.kind {
            CodeKind::Ptx => ("-ptx", "ptx", req.arch.replacen("sm_", "compute_", 1)),
            CodeKind::Cubin => ("-cubin", "cubin", req.arch.clone()),
        };
        std::fs::create_dir_all(&self.work_dir).map_err(unavailableNvcc)?;
        let job = format!(
            "{}_{}_{name}", std::process::id(), NEXT_JOB.fetch_add(1, Ordering::Relaxed)
        );
        let src = self.work_dir.join(&job);
        let out = self.work_dir.join(format!("{job}.{ext}"));
        let _scratch = Scratch(vec![src.clone(), out.clone()]);
        std::fs::write(&src, &req.source).map_err(unavailableNvcc)?;
        let output = Command::new(&self.nvcc)
            .args(["-x", "cu", mode])
            .arg(format!("-arch={arch}"))
            .arg("-o")
            .arg(&out)
            .arg(&src)
            .output()
            .map_err(unavailableNvcc)?;
        if !output.status.success() {
            let mut log = String::from_utf8_lossy(&output.stderr).into_owned();
            if log.trim().is_empty() {
                log = String::from_utf8_lossy(&output.stdout).into_owned();
            }
            return Err(CompilerError::Failed { log });
        }
        let bytes = std::fs::read(&out).map_err(unavailableNvcc)?;
        Ok(CodeImage { kind: req.kind, bytes })
    }
}

static NEXT_JOB: AtomicU64 = AtomicU64::new(0);

fn unavailableNvcc(e: impl ToString) -> CompilerError {
    CompilerError::Unavailable(e.to_string())
}
