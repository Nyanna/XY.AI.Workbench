use crate::a::arch_level::ArchLevel;
use crate::d::build_result::BuildResult;
use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type::DTypeD;
use crate::c::gpu_kernel::GpuKernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::a::load_failure::LoadFailure;
use crate::a::variant::Variant;
use crate::h::impl_kernel_register_request::b::impl_kernel_register_get::a::dtype_name::dtype_name;
use log::warn;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::String;
use std::string::ToString;
use crate::a::code_kind::CodeKind::Cubin;
use crate::a::code_kind::CodeKind::Ptx;
use crate::a::compiler_error::CompilerError::Failed;
use crate::a::kernel_error::KernelError::CompileError;
use crate::a::kernel_error::KernelError::ModuleLoadError;
use crate::a::load_failure::LoadFailure::PtxRejected;

impl KernelRegister {
    pub(crate) fn build(&self, key: &KernelKey, src: &KernelSource) -> BuildResult {
        let capability = self
            .capability
            .ok_or_else(|| {
                KernelError::Unavailable("no compute capability available".to_string())
            })?;
        let source = format!("{}{}", prelude(key.dtype, key.variant), src.body);
        let name = file_name(key);
        let ptx_req = CompileRequest {
            file_name: name.clone(),
            source: source.clone(),
            arch: key.arch.jit_arch(),
            kind: Ptx,
        };
        match self.compile_guarded(&ptx_req) {
            Ok(image) => {
                match self.load_guarded(&image, src.entry) {
                    Err(PtxRejected(reason)) => {
                        warn!(
                            "kernel '{}' PTX rejected by driver ({reason}); retrying with cubin for {}",
                            key.name, capability.jit_arch()
                        );
                        let cubin_req = CompileRequest {
                            file_name: name,
                            source,
                            arch: capability.jit_arch(),
                            kind: Cubin,
                        };
                        let image = match self.compile_guarded(&cubin_req) {
                            Ok(i) => i,
                            Err(CompilerError::Unavailable(t)) => {
                                return Err(ModuleLoadError(t));
                            }
                            Err(Failed { log }) => {
                                return Err(ModuleLoadError(log));
                            }
                        };
                        let loaded = self.load_guarded(&image, src.entry);
                        self.finish_load(key, src, loaded, Cubin)
                    }
                    other => self.finish_load(key, src, other, Ptx),
                }
            }
            Err(Failed { log }) => Err(CompileError { log }),
            Err(CompilerError::Unavailable(text)) => {
                let bytes = src
                    .precompiled
                    .and_then(|set| set.iter().find(|(a, _)| *a == key.arch))
                    .map(|(_, b)| *b);
                match bytes {
                    Some(bytes) => {
                        warn!(
                            "kernel '{}': compiler unavailable ({text}); using precompiled image",
                            key.name
                        );
                        let image = CodeImage {
                            kind: Cubin,
                            bytes: bytes.to_vec(),
                        };
                        let loaded = self.load_guarded(&image, src.entry);
                        self.finish_load(key, src, loaded, Cubin)
                    }
                    None => Err(ModuleLoadError(text)),
                }
            }
        }
    }
}

pub(crate) fn file_name(key: &KernelKey) -> String {
    let mut s = format!(
        "{}_{}_{}", key.name, dtype_name(key.dtype), key.arch.jit_arch()
    );
    if let Some(d) = key.variant.dim {
        s.push_str(&format!("_d{d}"));
    }
    if let Some(t) = key.variant.tile {
        s.push_str(&format!("_t{t}"));
    }
    s.push_str(".cu");
    s
}

pub(crate) fn prelude(dtype: DTypeD, variant: Variant) -> String {
    let (include, ty, load) = match dtype {
        DTypeD::F32 => ("", "float", "p[i]"),
        DTypeD::F16 => ("#include <cuda_fp16.h>\n", "__half", "__half2float(p[i])"),
        DTypeD::U8 => ("", "unsigned char", "(float)p[i]"),
        DTypeD::U32 => ("", "unsigned int", "(float)p[i]"),
        DTypeD::I64 => ("", "long long", "(float)p[i]"),
        DTypeD::BF16 => ("", "float", "p[i]"),
    };
    let mut s = String::new();
    s.push_str(include);
    s.push_str(&format!("typedef {ty} T;\n"));
    s.push_str(
        &format!(
            "__device__ __forceinline__ float load_f(const T* p, size_t i) {{ return {load}; }}\n"
        ),
    );
    s.push_str(
        "__device__ __forceinline__ float warp_reduce_sum(float v) {\n\
         \x20 for (int o = 16; o > 0; o >>= 1) v += __shfl_xor_sync(0xffffffffu, v, o);\n\
         \x20 return v;\n}\n\
         __device__ __forceinline__ float warp_reduce_max(float v) {\n\
         \x20 for (int o = 16; o > 0; o >>= 1) v = fmaxf(v, __shfl_xor_sync(0xffffffffu, v, o));\n\
         \x20 return v;\n}\n",
    );
    if let Some(d) = variant.dim {
        s.push_str(&format!("#define DIM {d}\n"));
    }
    if let Some(t) = variant.tile {
        s.push_str(&format!("#define TILE {t}\n"));
    }
    s
}
