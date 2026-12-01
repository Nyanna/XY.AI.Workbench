use std::option::Option;
use std::string::String;

pub(crate) struct FakeDriver(pub(crate) Option<String>, pub(crate) Option<(u32, u32)>, pub(crate) Option<String>);
