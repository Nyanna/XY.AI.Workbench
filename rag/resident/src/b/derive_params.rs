use crate::a::task_params::TaskParams;
use std::clone::Clone;
use std::ops::FnOnce;

/// Clone of `base` with `f` applied. `base` is unchanged.
pub(crate) fn derive_params(base: &TaskParams, f: impl FnOnce(&mut TaskParams)) -> TaskParams {
    let mut params = base.clone();
    f(&mut params);
    params
}

#[cfg(test)]
#[path = "test/derive_params.rs"]
mod tests;
