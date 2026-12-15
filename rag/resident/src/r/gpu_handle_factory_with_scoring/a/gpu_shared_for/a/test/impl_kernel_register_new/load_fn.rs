use crate::b::code_image::CodeImage;
use crate::a::load_failure::LoadFailure;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::result::Result;

pub(crate) type LoadFn = dyn Fn(&CodeImage, &str) -> Result<(), LoadFailure> + Send + Sync;
