use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::probe_nvcc::PROBENvcc;
use std::string::ToString;

pub(crate) fn requestNvcc(kind: CodeKind) -> CompileRequest {
    CompileRequest {
        file_name: "probe.cu".to_string(),
        source: PROBENvcc.to_string(),
        arch: "sm_75".to_string(),
        kind,
    }
}
