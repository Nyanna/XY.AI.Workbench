use crate::a::block::Block;
use std::marker::Send;

unsafe impl Send for Block {}
