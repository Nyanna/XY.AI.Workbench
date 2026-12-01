use crate::b::ptr_cell::PtrCell;
use std::marker::Send;

unsafe impl Send for PtrCell {}
