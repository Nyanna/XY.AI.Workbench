use crate::a::block::Block;
use std::marker::Sync;

unsafe impl Sync for Block {}
