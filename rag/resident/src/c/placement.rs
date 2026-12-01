use crate::b::placed::Placed;

pub(crate) enum Placement {
    Placed(Placed),
    AlreadyPresent,
}
