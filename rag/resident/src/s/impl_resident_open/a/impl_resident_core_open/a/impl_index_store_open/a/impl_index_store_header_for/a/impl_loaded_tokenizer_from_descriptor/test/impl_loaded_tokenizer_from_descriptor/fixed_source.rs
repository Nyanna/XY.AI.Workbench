use crate::b::resolved_normalization::ResolvedNormalization;
use std::result::Result;
use std::string::String;

pub(crate) struct FixedSource(pub(crate) Result<ResolvedNormalization, String>);
