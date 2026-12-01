use crate::a::raw_buf::RawBuf;
use std::marker::Send;

unsafe impl Send for RawBuf {}
