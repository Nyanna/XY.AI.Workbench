use crate::a::expand_step::ExpandStep;

pub(crate) struct IdleExpansion;

impl ExpandStep for IdleExpansion {
    fn expand_next(&mut self) -> bool { false }
}
