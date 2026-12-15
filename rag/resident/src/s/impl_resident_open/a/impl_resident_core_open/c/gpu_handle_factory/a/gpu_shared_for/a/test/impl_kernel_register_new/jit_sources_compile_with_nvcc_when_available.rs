use crate::b::compile_request::CompileRequest;
use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::env_kernel::EnvKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::a::metric::Metric;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel_scoring::MockCompilerKernelScoring;
use crate::a::variant::Variant;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::env_kernel_fn::envKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::variant_fn::variant;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::string::String;
use std::string::ToString;
use crate::a::metric::Metric::Dot;
use crate::a::metric::Metric::NegL2Sq;
use std::env::temp_dir;
use std::env::var;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;
use std::fs::write;
use std::process::Command;

#[test]
fn jit_sources_compile_with_nvcc_when_available() {
    let candidates = [
        var("CUDA_HOME").map(|h| format!("{h}/bin/nvcc")).unwrap_or_default(),
        "/usr/local/cuda-13.3/bin/nvcc".to_string(),
        "nvcc".to_string(),
    ];
    let dir = temp_dir()
        .join(format!("kernel_scoring_nvcc_{}", std::process::id()));
    create_dir_all(&dir).unwrap();
    for (metric, dtype, dim) in [
        (Dot, DTypeD::F32, 384u32),
        (Dot, DTypeD::F16, 384),
        (NegL2Sq, DTypeD::F32, 33),
        (NegL2Sq, DTypeD::F16, 1),
    ] {
        let e = envKernel();
        e.register.request(metric.kernel_name(), dtype, variant(dim)).unwrap();
        let req = e.compiler.requests.lock().unwrap()[0].clone();
        let src = dir.join(format!("{}_{:?}_{dim}.cu", metric.kernel_name(), dtype));
        let out = dir.join("out.ptx");
        write(&src, &req.source).unwrap();
        let mut status = None;
        for nvcc in candidates.iter().filter(|c| !c.is_empty()) {
            let run = Command::new(nvcc)
                .arg("-ptx")
                .arg(format!("-arch={}", req.arch))
                .arg("-o")
                .arg(&out)
                .arg(&src)
                .output();
            if let Ok(o) = run {
                status = Some(o);
                break;
            }
        }
        match status {
            None => {
                break;
            }
            Some(o) => {
                assert!(
                    o.status.success(), "nvcc failed for {}: {}", src.display(),
                    String::from_utf8_lossy(& o.stderr)
                );
            }
        }
    }
    let _ = remove_dir_all(&dir);
}
