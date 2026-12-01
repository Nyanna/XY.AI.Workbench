use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use std::option::Option;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct MockCompilerEmbedding {
    pub(crate) requests: Mutex<Vec<CompileRequest>>,
    pub(crate) fail: Option<CompilerError>,
}
