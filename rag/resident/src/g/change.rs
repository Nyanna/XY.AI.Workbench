use crate::a::change_error::ChangeError;
use crate::f::gap_context::GapContext;
use std::boxed::Box;
use std::marker::Send;
use std::ops::FnOnce;
use std::result::Result;

pub(crate) type Change = Box<
    dyn FnOnce(&GapContext) -> Result<(), ChangeError> + Send + 'static,
>;
