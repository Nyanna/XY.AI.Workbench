use crate::a::mem_info::MemInfo;
use std::result::Result;
use std::string::String;

pub(crate) struct MockArenas(pub(crate) Result<MemInfo, String>);
