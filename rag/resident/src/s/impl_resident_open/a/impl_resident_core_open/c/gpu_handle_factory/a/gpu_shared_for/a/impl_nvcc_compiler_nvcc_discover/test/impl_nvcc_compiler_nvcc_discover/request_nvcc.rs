use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::probe_nvcc::PROBENvcc;
use std::string::ToString;

pub(crate) fn requestNvcc(kind: CodeKind) -> CompileRequest {
    CompileRequest {
        file_name: "probe.cu".to_string(),
        source: PROBENvcc.to_string(),
        arch: "sm_75".to_string(),
        kind,
    }
}
