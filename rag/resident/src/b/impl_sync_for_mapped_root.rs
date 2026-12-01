use crate::a::mapped_root::MappedRoot;
use std::marker::Sync;

unsafe impl Sync for MappedRoot {}
