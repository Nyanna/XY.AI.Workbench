use crate::a::epoch::Epoch;

pub(crate) struct ReaderState {
    pub(crate) reported: Epoch,
    pub(crate) quiescent: bool,
}
