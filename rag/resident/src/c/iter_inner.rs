use crate::b::bit_iter::BitIter;
use crate::a::run::Run;
use std::option::Option;

pub(crate) enum IterInner<'a> {
    Runs { runs: std::slice::Iter<'a, Run>, cur: Option<Run> },
    Bitmap(BitIter<'a>),
}
