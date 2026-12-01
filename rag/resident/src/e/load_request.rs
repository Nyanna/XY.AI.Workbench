use crate::d::scope::Scope;
use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LoadRequest<I> {
    pub(crate) index: I,
    pub(crate) scope: Scope,
}
