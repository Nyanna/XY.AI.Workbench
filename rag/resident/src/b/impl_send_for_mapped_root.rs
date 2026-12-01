use crate::a::mapped_root::MappedRoot;
use std::marker::Send;

unsafe impl Send for MappedRoot {}
