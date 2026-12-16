use crate::b::bit_iter::BitIter;
use crate::a::run::Run;
use std::option::Option;
use std::slice::Iter;

pub(crate) enum IterInner<'a> {
    Runs { runs: Iter<'a, Run>, cur: Option<Run> },
    Bitmap(BitIter<'a>),
}
