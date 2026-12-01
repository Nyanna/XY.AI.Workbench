pub(crate) enum MetaSource<'a> {
    Given(&'a [u8]),
    Keep,
}
