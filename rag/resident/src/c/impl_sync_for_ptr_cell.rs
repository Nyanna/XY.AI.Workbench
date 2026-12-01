use crate::b::ptr_cell::PtrCell;
use std::marker::Sync;

unsafe impl Sync for PtrCell {}
