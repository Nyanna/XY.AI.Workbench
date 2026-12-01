pub(crate) struct SlotLoadStrategy<V> {
    pub(crate) value: V,
    pub(crate) bytes: u64,
    pub(crate) tick: u64,
}
