use crate::d::event::Event;

pub(crate) enum Readers {
    None,
    After(Event),
}
