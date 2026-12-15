use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, PartialEq)]
    pub(crate) enum Wait {
        Event,
        EventAfterAckProbe,
        Spin,
    }
