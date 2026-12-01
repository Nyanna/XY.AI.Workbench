use crate::b::compile_request::CompileRequest;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct MockCompilerKernelScoring {
    pub(crate) requests: Mutex<Vec<CompileRequest>>,
}
