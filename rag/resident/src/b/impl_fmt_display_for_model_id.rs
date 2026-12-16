use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::model_id::ModelId;
use std::fmt;

impl Display for ModelId {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(&self.0)
    }
}
