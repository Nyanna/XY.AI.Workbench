use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
#[cfg(test)]
use crate::c::kernel_compiler::tests::probe_nvcc::PROBENvcc;
use std::string::ToString;

pub(crate) fn requestNvcc(kind: CodeKind) -> CompileRequest {
    CompileRequest {
        file_name: "probe.cu".to_string(),
        source: PROBENvcc.to_string(),
        arch: "sm_75".to_string(),
        kind,
    }
}
