use crate::a::extensions::Extensions;
use std::clone::Clone;
use std::ops::FnOnce;

/// Clone of `base` (values shared) with `f` applied to the clone only.
pub(crate) fn derive_extensions(
    base: &Extensions,
    f: impl FnOnce(&mut Extensions),
) -> Extensions {
    let mut extensions = base.clone();
    f(&mut extensions);
    extensions
}
